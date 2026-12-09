//! 写时复制（COW）演示。
//!
//! rCore 的 `fork` 之后，父子进程映射同一批物理页；谁先写，谁才复制一页。
//! 这里用 `Rc` 的强引用计数把"这一页被几个进程映射着"直接暴露出来，
//! 复制时是真的向分配器申请一帧、把 4 KiB 内容搬过去，不是打印台词。

use std::cell::RefCell;
use std::rc::Rc;

use crate::frame::{FrameAllocator, FrameTracker, OutOfMemory};
use crate::memory::{PhysAddr, PhysMemory, PAGE_SIZE};

/// 一页可共享的物理帧。
///
/// `fork` 只克隆 `Rc`，引用计数加一；内容一个字节都不动。
pub struct CowPage {
    ppn: Rc<usize>,
}

impl CowPage {
    pub fn new(ppn: usize) -> Self {
        Self { ppn: Rc::new(ppn) }
    }

    pub fn ppn(&self) -> usize {
        *self.ppn
    }

    /// 当前有几个"进程"映射着这一页。
    pub fn refs(&self) -> usize {
        Rc::strong_count(&self.ppn)
    }

    /// 模拟 `fork`：新增一个映射，引用计数加一。
    pub fn fork(&self) -> Self {
        Self {
            ppn: Rc::clone(&self.ppn),
        }
    }

    /// 写入前的准备：独占就原地写，被共享就先复制一页。
    ///
    /// 返回 `Some(tracker)` 表示这次真的复制了，新帧归调用者所有；
    /// 返回 `None` 表示本来就独占，原地写即可。
    pub fn write_copy(
        &mut self,
        fa: &Rc<RefCell<FrameAllocator>>,
        mem: &mut PhysMemory,
    ) -> Result<Option<FrameTracker>, OutOfMemory> {
        if self.refs() == 1 {
            return Ok(None);
        }
        let tracker = FrameTracker::alloc(fa)?;
        copy_frame(PhysAddr(self.ppn() * PAGE_SIZE), tracker.start_pa(), mem);
        self.ppn = Rc::new(tracker.ppn());
        Ok(Some(tracker))
    }
}

/// 整页拷贝：按 8 字节搬，正好 512 次。
fn copy_frame(from: PhysAddr, to: PhysAddr, mem: &mut PhysMemory) {
    for offset in (0..PAGE_SIZE).step_by(8) {
        let value = mem.read_u64(PhysAddr(from.raw() + offset)).unwrap_or(0);
        if !mem.write_u64(PhysAddr(to.raw() + offset), value) {
            break;
        }
    }
}

/// 一次 COW 演示留下的数据，命令层直接拿去排版。
pub struct Demo {
    pub parent_ppn: usize,
    pub shared_ppn: usize,
    pub refs_shared: usize,
    pub child_ppn: usize,
    pub refs_parent: usize,
    pub refs_child: usize,
    pub content_kept: bool,
    pub allocated_before: usize,
    pub allocated_peak: usize,
    pub allocated_end: usize,
}

/// 跑一遍完整的演示：父进程分配 → fork 共享 → 子进程写入触发复制 → 收尾归还。
pub fn demo(fa: &Rc<RefCell<FrameAllocator>>, mem: &mut PhysMemory) -> Result<Demo, String> {
    let allocated_before = fa.borrow().stats().allocated;

    // 父进程先拿一页，并写一个能认出来的值。
    let parent_tracker = FrameTracker::alloc(fa).map_err(|_| "物理帧耗尽".to_string())?;
    let parent_ppn = parent_tracker.ppn();
    if !mem.write_u64(parent_tracker.start_pa(), 0x2026_1206) {
        return Err("页内写入失败".to_string());
    }

    let parent = CowPage::new(parent_ppn);
    let mut child = parent.fork();
    let shared_ppn = child.ppn();
    let refs_shared = child.refs();

    let child_tracker = child
        .write_copy(fa, mem)
        .map_err(|_| "物理帧耗尽".to_string())?;
    let child_ppn = child.ppn();
    let content_kept = child_tracker
        .as_ref()
        .and_then(|tracker| mem.read_u64(tracker.start_pa()))
        == Some(0x2026_1206);

    let refs_parent = parent.refs();
    let refs_child = child.refs();
    let allocated_peak = fa.borrow().stats().allocated;

    drop(parent_tracker);
    drop(child_tracker);
    let allocated_end = fa.borrow().stats().allocated;

    Ok(Demo {
        parent_ppn,
        shared_ppn,
        refs_shared,
        child_ppn,
        refs_parent,
        refs_child,
        content_kept,
        allocated_before,
        allocated_peak,
        allocated_end,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (PhysMemory, Rc<RefCell<FrameAllocator>>) {
        let base = PhysAddr::new(0x8000_0000);
        let mem = PhysMemory::new(base.raw(), 16 * PAGE_SIZE);
        let fa = FrameAllocator::new(base, PhysAddr::new(base.raw() + 16 * PAGE_SIZE));
        (mem, Rc::new(RefCell::new(fa)))
    }

    #[test]
    fn fork_only_bumps_refcount() {
        let (_mem, fa) = fixture();
        let frame = FrameTracker::alloc(&fa).unwrap();
        let parent = CowPage::new(frame.ppn());
        let child = parent.fork();

        assert_eq!(parent.ppn(), child.ppn(), "fork 不应该换页");
        assert_eq!(child.refs(), 2);
        assert_eq!(parent.refs(), 2);
    }

    #[test]
    fn write_shared_copies_a_frame() {
        let (mut mem, fa) = fixture();
        let frame = FrameTracker::alloc(&fa).unwrap();
        let parent = CowPage::new(frame.ppn());
        mem.write_u64(frame.start_pa(), 0x1234);

        let mut child = parent.fork();
        let copied = child.write_copy(&fa, &mut mem).unwrap();

        assert!(copied.is_some(), "共享页写入时必须复制");
        assert_ne!(child.ppn(), parent.ppn(), "复制后父子应各占一页");
        assert_eq!(parent.refs(), 1);
        assert_eq!(child.refs(), 1);
        assert_eq!(
            mem.read_u64(PhysAddr(child.ppn() * PAGE_SIZE)),
            Some(0x1234),
            "复制出来的页要带上原内容"
        );
    }

    #[test]
    fn write_alone_stays_in_place() {
        let (mut mem, fa) = fixture();
        let frame = FrameTracker::alloc(&fa).unwrap();
        let mut page = CowPage::new(frame.ppn());
        let before = page.ppn();

        let copied = page.write_copy(&fa, &mut mem).unwrap();

        assert!(copied.is_none(), "独占时不该复制");
        assert_eq!(page.ppn(), before);
    }

    #[test]
    fn demo_returns_frames_after_finish() {
        let (mut mem, fa) = fixture();
        let before = fa.borrow().stats().allocated;
        let demo = demo(&fa, &mut mem).unwrap();

        assert_eq!(demo.refs_shared, 2);
        assert_eq!((demo.refs_parent, demo.refs_child), (1, 1));
        assert_ne!(demo.child_ppn, demo.parent_ppn);
        assert!(demo.content_kept, "复制后的页内容必须与原来一致");
        assert_eq!(demo.allocated_peak, before + 2, "父页 + 复制出的一页");
        assert_eq!(demo.allocated_end, before, "演示结束要归还全部帧");
    }
}
