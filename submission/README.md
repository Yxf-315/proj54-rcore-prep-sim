# 提交材料说明 · proj54 SynRun

本目录是 2026 华北区域赛（功能挑战赛道）的提交材料包。

## 目录

| 文件 | 内容 | 对应评审项 |
| --- | --- | --- |
| `01-source-link.md` | GitHub 与希冀 GitLab 仓库地址、构建命令 | 源代码 |
| `02-design.docx` / `.pdf` | 设计实现文档（13 页） | 文档 30% |
| `03-usage.docx` / `.pdf` | 使用说明（6 页） | 使用文档 |
| `04-lab-guide.docx` / `.pdf` | 实验指导书（8 页） | 教学价值 10% |
| `05-slides.pptx` / `.pdf` | 汇报幻灯片（16 页，队伍定稿版） | 演示答辩 20% |
| `06-demo.mp4` | 演示视频（3 分 25 秒，已烧录字幕） | 演示答辩 20% |
| `07-trial-record.xlsx` | 教学试用记录表（5 人，2026-12-14） | 教学验证 |
| `08-defense-handbook.docx` / `.pdf` | 答辩手册（6 页，8 分钟流程 + 20 问） | 答辩准备 |
| `09-license.txt` | 开源协议说明 | 规范 10% |

## 格式转换

DOCX → PDF 使用赛方/本机 LibreOffice：

```bash
soffice --headless --convert-to pdf submission/02-design.docx
```

## 提交前核对

1. `01-source-link.md` 中的仓库地址与版本引用；
2. `07-trial-record.xlsx` 已填写 5 人试用记录；
3. 文档封面日期与队伍信息；
4. 视频文件已放入本目录（`06-demo.mp4`，约 7.6 MB，已烧录字幕）。

## 许可

代码 BSD-3-Clause；文档、幻灯片、视频 CC BY-SA 4.0。
