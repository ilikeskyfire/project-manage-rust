# 测试规范（test）

测试用例、测试数据与自测流程的唯一说明文档。项目范围见根 [agent.md](../agent.md)，前端页面规格见 [frontend/agent.md](../frontend/agent.md)，后端接口与业务规则见 [backend/agent.md](../backend/agent.md)。

## 1. 定位与原则

- **TDD 先行**：每个功能先写测试用例与测试数据，跑红 → 实现 → 跑绿 → 重构，再进入下一个功能。
- **一个功能一个垂直切片**：功能 = 后端接口/业务规则 + 前端页面/交互 + 对应测试，三者一起算「完成」，不接受只写完代码不写测试。
- **黄金数据唯一**：测试数据集中在 `test/fixtures/`，前后端测试共用同一份，避免各写各的导致断言不一致。
- **时间可复现**：所有断言依赖的“今天”固定为 **2026-11-26（周四）**，用 `vi.setSystemTime` 或等价手段锁定；开发 seed 复用同样结构但日期相对真实今天生成。

## 2. TDD 工作流（每个功能循环一次）

```
1. 领取功能（对应里程碑 M1–M7 的一项）
2. 写测试用例 + 准备 fixture（先在 test/fixtures 补齐数据，再写用例）
3. RED   跑测试 → 确认失败（失败原因 = 功能尚未实现，而非断言写错）
4. GREEN 写最小实现 → 跑测试 → 全绿
5. REFACTOR 消除重复/理顺结构 → 跑测试 → 仍全绿
6. 自测  按第 6 节 checklist 手动过一遍 + 跑分层测试
7. 收口  typecheck + lint + build 通过后才算完成
```

硬性规则：
- 不先写测试直接写实现的代码，一律视为未完成，回退补测。
- RED 阶段必须看到「因为缺实现而失败」的证据（贴到提交说明），不是「跑都跑不起来」的假红。
- 每次改动影响已有接口/组件时，先更新对应 fixture 与用例，再改实现。

## 3. 测试分层与工具

| 层 | 位置 | 工具 | 何时运行 |
| --- | --- | --- | --- |
| 后端单元/集成 | `backend/src/**/__tests__/*.test.ts` | Vitest + supertest + 独立 test.db | 每完成一个后端接口 |
| 前端单元 | `frontend/src/lib/__tests__/*.test.ts` | Vitest | 每写一个纯函数 |
| 前端组件 | `frontend/src/**/*.test.tsx` | Vitest + RTL + msw | 每完成一个组件 |
| E2E | `test/e2e/*.spec.ts` | Playwright + 真实前后端 + e2e.db | 每个里程碑末 + 提交前 |

- 单元/集成测试落在各自包内；`test/` 只放**用例总清单的落地文件**、**共享 fixtures** 与 **E2E 测试**。
- msw handler 统一读 `test/fixtures`，后端测试 `beforeEach` 用 fixture 建数、`beforeEach` 清库，禁止测试内硬编码第二套数据。

## 4. 目录结构

```
test/
├── agent.md               # 本文档
├── fixtures/              # 黄金测试数据（JSON，前后端共用）
│   ├── user.json          # 唯一模拟用户
│   ├── projects.json      # 2 个项目
│   ├── task-statuses.json # prj_1 的 4 个默认状态列
│   ├── tasks.json         # 8 个任务（覆盖各状态/优先级/标签/子任务/7天内到期）
│   ├── phases.json        # 3 个阶段（已完成/进行中/未开始）
│   ├── milestones.json    # 3 个里程碑
│   ├── docs.json          # 3 篇文档
│   ├── devlogs.json       # 2 篇开发日志
│   ├── bugs.json          # 4 个 Bug（覆盖 severity/status）
│   ├── time-entries.json  # 本周工时记录
│   └── activities.json    # 概览「最新更新」动态
├── e2e/                   # Playwright 用例（跨前后端验收）
│   └── *.spec.ts
└── cases/                 # 用例清单落地（按功能拆分，可执行检查表）
    ├── 01-workspace.md
    ├── 02-overview.md
    ├── 03-tasks.md
    ├── 04-roadmap.md
    ├── 05-calendar.md
    ├── 06-time.md
    ├── 07-docs.md
    ├── 08-bugs.md
    ├── 09-devlogs.md
    └── 10-global.md
```

> `cases/` 是第 5 节清单的展开版，每个文件列出「前置数据 / 操作步骤 / 期望结果」，作为手动自测与后续补自动化测试的依据；随功能逐步补充，不要求一次性写满。

## 5. 测试用例总清单

### 5.1 后端（接口 + 业务规则）
| 模块 | 必测用例 | 断言要点 |
| --- | --- | --- |
| 项目 | 创建 / 列表统计 / 详情 / 更新 / 删除 | 201 并生成 4 个默认状态列；`summary` 三计数正确；删除级联清空；404 语义 |
| 项目 | 校验失败 | 缺 `name`/`tagline`/`types` 返回 400 且 `details` 含字段路径 |
| 导入导出 | 导出→导入→新 id | 导入 version 不符 400；失败整体回滚 |
| 状态列 | 增 / 重命名 / 排序 / 删除 | 删除时任务迁移到待办；重名 409；无可迁列 400 |
| 任务 | 增删改查 / 移动状态 | 新建落第一列；进入 `isDone` 写 `completedAt`、移出清空；PATCH 部分更新不覆盖；子任务全量替换 |
| 概览 | 聚合接口 | 固定时间下 `openTasks/weekDone/openBugs/weekHours` 与 fixture 一致；`dueSoon` 只含 7 天内未完成；`currentPhase` 选择正确 |
| 阶段/清单 | 增 / 勾选 / 改 / 删 | 清单项全量覆盖；日期越界 400 |
| 里程碑 | 增删改查 | 字段完整 |
| 文档 | 增删改查 + 自动保存 | 更新 `updatedAt`；搜索 `q` 命中 |
| 日志 | 增删改查 + 关联 | `relatedIds` JSON 编解码正确 |
| Bug | 增删改查 / 筛选 / 状态切换 / CSV | severity/status 筛选；转 resolved 写 `resolvedAt`；CSV 含 BOM、引号与换行转义 |
| 工时 | 补记 / 删除 / 周统计 | 周一边界统计；hours 越界 400；删任务 `taskId` 置空保留记录 |
| 上传 | 合法 / 超限 / 错误 MIME | 返回 URL 且文件落盘；>2MB 413；错误类型 400 |
| 搜索 | 跨模块分组 | 中文命中；空 `q` 空分组；每组 ≤20 |
| 错误格式 | 400/404/409/500 | 响应体结构一致，无堆栈泄漏 |
| me / reset | 返回用户 / 重置数据 | `/api/me` 唯一用户；`/api/dev/reset` 恢复种子 |

### 5.2 前端（纯函数 + 组件 + 交互）
| 模块 | 必测用例 |
| --- | --- |
| lib/date | 本周边界（周一 00:00 / 下周一 00:00）、`daysUntil` 相对天数、过期判断 |
| lib/progress | 百分比、完成数/总数、除零返回 0 |
| lib/csv | 前端导出的转义（逗号/引号/换行） |
| lib/avatar | 渐变色 + 首字、空名兜底 |
| UserMenu | 开合、三项动作、重置后清缓存 |
| Tag | 选中态切换、多选 |
| TaskCard | 过期红色、子任务进度、优先级色条 |
| Kanban | 拖拽调 PATCH 并乐观更新、失败回滚 |
| MarkdownEditor | 800ms 防抖保存、预览切换 |
| ConfirmDialog | 确认/取消回调、Esc 关闭 |
| Bug 筛选 | chips 请求参数正确、计数更新 |
| EmptyState | 各页空态渲染引导 |

### 5.3 E2E（跨前后端验收，必须全绿）
| # | 场景 | 期望 |
| --- | --- | --- |
| E1 | 工作台新建项目 | 提交后进入 `/p/:id/overview`，侧栏出现项目名 |
| E2 | 任务拖拽 | 待办→进行中，刷新仍在进行中，概览“正在运行”出现该任务 |
| E3 | Bug 全流程 | 记录“严重”→统计+1→切已解决→已解决+1 |
| E4 | 文档自动保存 | 新建→输入→等 800ms→刷新内容仍在 |
| E5 | 工时补记 | 补 1.5h→周合计与柱状图更新→重启后端数据仍在 |
| E6 | 重置演示数据 | 用户菜单重置→项目列表回到种子状态 |

## 6. 每个功能的自测 checklist（Definition of Done）

每完成一个功能，按下表逐项勾选后才能标记「完成」并进入下一个功能。

```text
[ ] 已写测试用例与 fixture，并先跑出「因缺实现而失败」的红
[ ] 实现后对应单元/集成测试全绿
[ ] typecheck 无错误、lint 无告警
[ ] 页面手动走通一遍主流程（建→改→刷新→删）
[ ] 加载态、空状态、错误态都实际看到过
[ ] 1280×800 与 1920×1080 下无横向滚动、无遮挡
[ ] 控制台无报错、无 404、无 React key 警告
[ ] 相关统计/列表联动刷新正确
[ ] 本功能的 E2E 用例（若已覆盖）全绿
```

## 7. 测试数据规范（fixtures）

### 7.1 通用约定
- 位置：`test/fixtures/`，文件名即资源名复数；一个文件一个顶层 JSON 数组（`user.json` 为单对象）。
- 编码 UTF-8；日期字符串用 ISO 8601，纯日期字段用 `YYYY-MM-DD`，时间戳带 `Z`。
- **日期锚点**：`today = 2026-11-26`，本周 `2026-11-23 ~ 2026-11-29`。所有「7 天内到期」「本周完成」「本周工时」的断言基于此区间，任何 fixture 改动不得破坏该锚点。

### 7.2 id 前缀约定
| 资源 | 前缀 | 示例 |
| --- | --- | --- |
| 用户 | `usr_` | `usr_1` |
| 项目 | `prj_` | `prj_1` |
| 状态列 | `sts_` | `sts_1` |
| 任务 | `tsk_` | `tsk_1` |
| 子任务 | `sub_` | `sub_1` |
| 阶段 | `pha_` | `pha_1` |
| 阶段清单 | `phi_` | `phi_1` |
| 里程碑 | `mls_` | `mls_1` |
| 文档 | `doc_` | `doc_1` |
| 日志 | `log_` | `log_1` |
| Bug | `bug_` | `bug_1` |
| 工时 | `tme_` | `tme_1` |
| 活动 | `act_` | `act_1` |

### 7.3 多值字段
- 项目 `types/stacks/platforms`、任务 `labels`、日志 `relatedIds` 在 fixture 中用 JSON 数组；入库为 JSON 文本，断言时反序列化比较，不直接比字符串。
- 枚举类字段（`priority`、`severity`、`status`、`color`）用字符串字面量，取值与 backend 的 zod schema 一致。

### 7.4 消费方式
- 后端：`globalSetup` 跑 `prisma migrate deploy`，测试 `beforeEach` 清库后按 fixture 插入最小集合；`vi.setSystemTime(new Date('2026-11-26T00:00:00+08:00'))`。
- 前端：msw handler 读取同一份 fixture 作为响应；组件测试断言依赖 fixture 中的确定值（如 `tsk_1` 高优先级、`bug_1` major）。
- E2E：`playwright` 的 `webServer` 用 `DATABASE_URL=file:./e2e.db` 启动，globalSetup 执行 seed（数据 = fixtures 的种子形态）。

### 7.5 新增 fixture 规则
- 加字段先改 `backend/prisma/schema.prisma` 与 zod schema，再补 fixture，最后改测试——顺序反了会拿到假绿。
- 任何 fixture 变更都必须说明影响到的用例；破坏「今天」锚点的变更需同步更新所有日期断言。

## 8. 命令与门槛

```bash
npm run test -w backend          # 后端单元/集成
npm run test -w frontend         # 前端单元/组件
npm run test:e2e -w frontend     # 或根目录 test:e2e（Playwright）
npm run typecheck                # 全仓类型检查
npm run lint                     # 全仓 lint
npm run build                    # 全仓构建
```

门槛（提交前必须满足）：
- 后端 `services/` 行覆盖 ≥ 80%，路由关键路径全覆盖。
- 前端 `lib/` 行覆盖 ≥ 80%，核心组件有渲染 + 交互断言。
- E2E 6 条（E1–E6）全绿。
- 上述命令全部无错误、无告警。

## 9. 与里程碑的对应关系

| 里程碑 | 完成后必须新增的测试 |
| --- | --- |
| M1 工程与数据层 | me/reset 接口、date/progress/avatar 纯函数、AppShell/UserMenu 组件 |
| M2 工作台+新建项目 | 项目 CRUD、summary 统计、ProjectModal 校验、导入导出 |
| M3 概览+任务看板 | 概览聚合、任务 CRUD/移动、状态列、Kanban 拖拽、Bug 不涉及 |
| M4 路线图+日历 | 阶段/清单/里程碑、日期越界校验、日历事件聚合 |
| M5 工时+文档 | 周统计、计时器写记录、文档自动保存、MarkdownEditor 防抖 |
| M6 Bug+日志+AI | Bug 筛选/状态/CSV、日志关联、AI 抽屉纯前端 |
| M7 收尾 | 空态/Toast/确认框、响应式、重置数据、E2E 全量回归 |

## 10. 提交说明规范
每次提交附上：
1. 本次功能点（对应里程碑/功能编号）。
2. 新增/修改的测试用例文件名与 fixture 名。
3. RED 阶段失败证据（一句话描述失败原因）与 GREEN 结果（测试通过数量）。
4. 手动自测 checklist 的勾选结果。
