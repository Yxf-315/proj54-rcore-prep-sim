# 答辩问答准备

按"评委可能追问什么"整理的，每问给结论和依据，现场照着说就行。

## 1. 为什么只做 Sv39 一个知识点？

赛题要求单点深挖。地址翻译在 QEMU 里只能看到一行日志，我们把页表搬到用户态，
逐级打印 PTE、人为制造缺页，观察成本从"改内核 + 重启"降到一条命令。

## 2. 和 rCore 原版是什么关系？

是对照实现，不是复刻内核。`src/paging.rs` 的 `map/unmap/translate/walk` 与
`os/src/mm/page_table.rs` 同构，页表真的存在模拟内存里，靠 `PhysMemory::read_u64`
逐级读。三处有意的差异：

- `unmap` 会回收变空的中间级页表，rCore 不回收，长时间跑会漏帧；
- `walk` 多了逐级表格输出，方便课堂讲；
- 加了 2 MiB 大页与 COW 演示，为 Lab4 铺路。

## 3. 怎么证明数据不是写死的？

页表帧和数据帧来自同一个分配器，PTE 写错一位翻译就错。命中后 `translate` 真的回写
A/D 位（`src/paging.rs` 的 `translate`），`access_sets_a_and_d_bits` 断言这两位进了内存。

## 4. 为什么 `FrameTracker` 不实现 `Clone`？

一帧只能有一个主人，`Clone` 会让两个句柄都以为自己拥有它，析构时重复释放。
要共享就显式包 `Rc`，这也正是 COW 的起点。对应 Rust 的 E0382。

## 5. `unmap` 回收空页表，怎么保证不误伤共享表？

自底向上判断，只有当前这张表 512 项全空才归还，并且先清上级 PTE 再释放
（`PageTable::unmap_at` 配合 `table_is_empty`）。`unmap_keeps_shared_page_tables`
专门测"两个 VA 共用一张 L0 表，拆掉一个不能动另一个"。

## 6. 2 MiB 大页要注意什么？

三条：VA 和 PA 都按 2 MiB 对齐；整段必须落在物理内存里，不能只查页首；
`unmap` 只接受页首地址，否则一个页内地址会把整张大页拆掉。对应
`MisalignedBig`、`BadPhysAddr`、`NotPageBase` 三个错误，都有测试。

## 7. COW 的引用计数是假的吗？

是 `Rc::strong_count`，不是自己数的。`fork` 只克隆 `Rc`；写入时若计数大于 1，
就向分配器申请新帧、整页拷 4 KiB，再换成自己的帧。
`demo_returns_frames_after_finish` 断言演示结束后分配器帧数回到开始值。

## 8. 59 个测试分别测什么？

单元 53 个：地址拆分与边界、分配/复用/耗尽、RAII 泄漏、三级遍历、缺页与权限、A/D 位、
重复映射、大页、空表回收、`unmap` 页首、COW、命令解析；用例回归 1 个，跑 `cases/` 下
11 个 `.case`；端到端 5 个，覆盖 CLI 的 `-c`、`--exec`、`--check`。

## 9. 零依赖的好处和代价？

好处是评审环境断网也能 `cargo build`，不会栽在 `clap`/`crossterm` 的版本上。
代价是参数解析、颜色、表格对齐都得自己写，`ui.rs` 里还处理了中文双宽。

## 10. 为什么用 `.case` 而不是全写成 Rust 测试？

`.case` 是给学生看的：`name` / `cmd` / `want` 三段，改一行就能加一个观察点。
老师不改代码也能加题，教学场景比 Rust 测试更顺手。

## 11. 现场演示万一出问题怎么办？

`memlab --exec examples/tour.txt` 一条命令跑完全流程，输出稳定；另有 Dockerfile
和预编译二进制，断网环境也能演示。

## 12. 下一步做什么？

Lab4 任务切换：让 TCB 持有自己的页表和帧，`task fork` 复制地址空间，
`task switch` 打印上下文切换；现在的 `CowPage` 可以直接拿去做写时复制。

## 13. 两个人怎么分工？

按实际分工讲，建议一个人讲设计实现与现场演示（帧分配器、页表、大页、COW），
另一个人讲选题背景、教学设计（指导书、测例、试用记录）与后续计划。
