# DevHub 研发项目管理（Rust 版）

前后端一体的研发项目管理系统。后端使用 **Axum + SQLx + SQLite**，前端使用 **React + Vite + Tailwind**，前端构建产物通过 `rust-embed` 编译进单个二进制，最终产出一个可直接运行的可执行文件。

## 功能

- 项目 / 任务看板 / 状态列 / 子任务
- 阶段与里程碑（路线图）
- Bug 追踪（含创建任务 + 通知 + CSV / XLSX 导出）
- 文档、开发日志、工时、版本
- 成员与 RBAC 权限、站内通知
- AI 助手（DeepSeek 流式对话）
- 概览统计、全局搜索、导入 / 导出

## 技术栈

| 层 | 技术 |
|---|---|
| 后端 | Rust + Axum 0.8 + SQLx 0.8 + SQLite |
| 前端 | React 19 + TypeScript + Vite + Tailwind 4 |
| 打包 | `rust-embed` 将前端 `dist` 嵌入二进制 |

## 目录结构

```
.
├── rust/                 # 后端（Axum + SQLx）
│   ├── migrations/       # SQLite 数据模型
│   └── src/
│       ├── routes/       # API 路由
│       ├── services/     # 业务逻辑
│       └── static_files.rs  # 嵌入前端静态资源
├── frontend/             # 前端（React + Vite）
└── .github/workflows/    # 多平台 release 构建
```

## 本地运行

默认端口 **20000**，可用 `PORT` 环境变量覆盖。

```powershell
# 1. 构建前端（产出 frontend/dist）
cd frontend
npm install
npm run build

# 2. 运行后端（debug 模式会从磁盘读 frontend/dist）
cd ../rust
cargo run
```

访问 http://localhost:20000

> 首次运行会自动建表并填充演示数据；数据保存在运行目录下的 `devhub.db`。

## 发布构建（单文件）

```powershell
cd frontend && npm run build
cd ../rust && cargo build --release
# 产物：rust/target/release/devhub-rust.exe（已内嵌前端，无需 dist）
```

## 多平台 Release

推送到 `v*` 标签会触发 GitHub Actions，自动构建并发布以下平台的可执行文件：

| 平台 | target |
|---|---|
| Windows 64 位 | `x86_64-pc-windows-msvc` |
| Windows 32 位 | `i686-pc-windows-msvc` |
| Linux x86_64（Ubuntu/Debian，glibc） | `x86_64-unknown-linux-gnu` |
| Linux x86_64（静态 musl，兼容 CentOS 等） | `x86_64-unknown-linux-musl` |

## 环境变量

| 变量 | 说明 | 默认 |
|---|---|---|
| `PORT` | 监听端口 | `20000` |
| `DATABASE_URL` | SQLite 连接串 | `sqlite:devhub.db` |
| `DEEPSEEK_API_KEY` | AI 助手密钥 | 空 |
| `DEEPSEEK_BASE_URL` | AI 接口地址 | `https://api.deepseek.com` |
| `DEEPSEEK_MODEL` | AI 模型 | `deepseek-chat` |
