# DevHub 前端（frontend）

前端实现、测试与验收的唯一说明文档。项目总览、功能范围见根目录 [agent.md](../agent.md)，接口细节见 [backend/agent.md](../backend/agent.md)。

## 1. 职责与边界
- 负责全部界面、交互与服务端状态管理，是用户唯一可见的产物。
- 所有业务数据通过 `/api` 读写，**不直连数据库**；localStorage 只允许保存界面偏好（侧栏折叠、上次访问项目、计时器起点）。
- 契约以根文档的 API 表与 backend 的 zod schema 为准；前端 `src/types/api.ts` 是契约的只读镜像，字段变更必须与 backend 同步提交。
- 不做登录页与鉴权拦截，顶部用户直接使用 `GET /api/me` 的结果。

## 2. 技术栈
| 能力 | 方案 |
| --- | --- |
| 框架 | React 19 + TypeScript（strict） |
| 构建 | Vite + `@vitejs/plugin-react` |
| 样式 | Tailwind CSS 4（`@tailwindcss/vite`，令牌写在 `@theme`） |
| 路由 | react-router-dom 7（`createBrowserRouter`） |
| 服务端状态 | @tanstack/react-query 5 |
| 图标 | lucide-react |
| 日期 | dayjs + `dayjs/locale/zh-cn` |
| Markdown | react-markdown + remark-gfm |
| 单元/组件测试 | Vitest + jsdom + @testing-library/react + msw |
| 端到端测试 | Playwright |

## 3. 目录结构
```
frontend/
├── agent.md
├── index.html
├── vite.config.ts          # react、tailwind、/api 与 /uploads 代理
├── tsconfig.json
├── playwright.config.ts
└── src/
    ├── main.tsx
    ├── App.tsx             # QueryClientProvider + RouterProvider + ToastProvider
    ├── router.tsx
    ├── styles/index.css    # @import "tailwindcss" + @theme 令牌 + 全局基础样式
    ├── types/api.ts        # 与 backend 契约对应的 DTO 类型
    ├── api/
    │   ├── client.ts       # fetch 封装、ApiError、错误解析
    │   ├── projects.ts  tasks.ts  statuses.ts  phases.ts  milestones.ts
    │   └── docs.ts  devlogs.ts  bugs.ts  time.ts  search.ts  uploads.ts  me.ts
    ├── hooks/
    │   ├── useProjects.ts  useOverview.ts  useTasks.ts  useDocs.ts
    │   ├── useBugs.ts  useTimeEntries.ts  useRoadmap.ts  useMe.ts
    │   └── useDebouncedValue.ts  useTimer.ts
    ├── lib/
    │   ├── cn.ts  date.ts  avatar.ts  csv.ts  progress.ts  constants.ts
    ├── components/
    │   ├── layout/   AppShell.tsx  ProjectSidebar.tsx  TopBar.tsx  UserMenu.tsx
    │   ├── ui/       Button  Card  Modal  Drawer  Tag  Input  Select  Textarea
    │   │             Progress  ProgressRing  Skeleton  EmptyState  Toast  ConfirmDialog
    │   └── feature/  ProjectCard  ProjectModal  CoverPicker  LogoPicker
    │                 KanbanColumn  TaskCard  TaskModal  BugRow  BugModal
    │                 PhaseCard  MilestoneCard  CalendarGrid  TimerCard
    │                 MarkdownEditor  DocList  DevlogEditor  AiAssistant  CommandPalette
    └── pages/
        ├── Workspace.tsx
        └── project/  Overview  Tasks  Roadmap  Calendar  Time  Docs  Bugs  Devlogs
```

## 4. 环境与命令
`.env.development`：
```
VITE_API_BASE=/api
```
开发时由 Vite 把 `/api`、`/uploads` 代理到 `http://localhost:4001`，生产同源直接访问，不写死后端域名。

```bash
npm install                 # 根目录执行，安装全部 workspace
npm run dev:frontend        # 5173
npm run test -w frontend    # Vitest 单次
npm run test:watch -w frontend
npm run test:e2e -w frontend
npm run typecheck -w frontend
npm run build -w frontend
```

前置条件：后端已启动并完成 migrate + seed，否则页面进入错误态（顶部提示“无法连接服务，请确认后端已启动”，提供重试按钮）。

## 5. 信息架构与路由
```
/                        工作台
/p/:projectId/overview   概览
/p/:projectId/tasks      任务
/p/:projectId/roadmap    路线图
/p/:projectId/calendar   日历
/p/:projectId/time       工时
/p/:projectId/docs       文档
/p/:projectId/bugs       Bug 追踪
/p/:projectId/devlogs    开发日志
```
- 未知路径重定向 `/`；项目不存在时渲染 `ProjectNotFound`（说明 + 返回工作台）。
- 工作台使用独立布局（顶栏 + 内容区居中）；项目页使用 `AppShell`（左 260px 项目侧栏 + 顶栏 + 内容区）。
- 侧栏结构：项目卡片（Logo、名称、切换菜单）→ 搜索 → 概览 → 路线图与制作（任务、路线图、日历、工时）→ 文档与资料（文档）→ 测试与记录（Bug 追踪、开发日志）→ 添加功能（占位提示）→ AI 助手入口（F2）。

## 6. 页面详细要求

### 6.1 工作台
- 顶栏：左侧产品名；右侧时钟图标（点击显示当前时间 Toast）与用户头像菜单。
- Hero 区：小标签“工作台”、主标题“开始你的项目”、统计行“X 个项目 · X 个待办任务 · X 条文档”（来自 `GET /api/projects` 的 `summary`）。
- 两个动作卡：`新建项目`（打开 ProjectModal）、`导入备份`（选择 JSON → `POST /api/projects/import`，成功后跳转新项目概览）。
- 我的项目：网格布局（≥1600px 3 列，其余 2 列，卡片最大 380px）。卡片包含：16:9 封面（渐变或上传图）、悬浮在封面左下角的 Logo、名称、tagline、类型标签（最多 3 个 + `+N`）、描述两行截断、进度条与百分比、底部“X 个待办 / 最近活跃 X 天前”。
- 空状态：无项目时显示引导卡片（新建 / 导入两个按钮）。
- 新建项目弹窗参考截图：左侧深色预览（名称、tagline、类型/技术栈/平台摘要），右侧表单可滚动。
  - 字段：项目名称（必填，2–40 字）、Logo（16 个预设图标 / 上传 / 不使用）、封面（4 个渐变预设 / 上传）、类型多选（至少 1 个）、技术栈多选（至少 1 个）、目标平台多选（至少 1 个）、一句话定位（必填，≤60 字）。
  - 提交按钮“开始创作”，提交中禁用；成功后关闭弹窗并跳到 `/p/:id/overview`。
  - 图片先调 `POST /api/uploads` 得到 URL 再随表单提交，禁止 dataURL。

### 6.2 概览
- 头部：Logo、项目名、类型/技术栈/平台标签、右侧分段控件“概览 / 数据统计”。
- 阶段横幅：当前阶段名 + 阶段描述 + 阶段目标问题（斜体）；右侧进度环显示剩余天数（阶段结束日 − 今天）与“已完成 x/y”。
- 四张统计卡：未完成任务、本周完成、未解决 Bug、本周工时（`GET /api/projects/:id/overview` 的 `stats`）。
- 内容网格（两列，窄屏单列）：
  - 正在运行：最多 3 条，显示标题、截止日期，点击打开任务详情；“查看全部”跳任务页。
  - 待处理 Bug：最多 2 条，严重度徽标；“查看全部”跳 Bug 页。
  - 最新更新：最近 5 条动态（任务/文档/Bug/日志），带类型色点与时间。
  - 7 天内到期：最多 2 条任务。
  - 最新开发日志：标题、日期、正文摘要，点击进入日志页。
- “数据统计”视图：任务状态分布条形图、Bug 严重度分布、近 7 天工时柱状图，全部用现有接口聚合（先拉 `/tasks`、`/bugs`、`/time-entries`）。
- 加载时使用骨架屏；接口失败显示错误卡片与重试。

### 6.3 任务看板
- 顶部：标题“任务”+ 未完成数量、搜索框、标签筛选 chips（前端/后端/设计/测试/数据/运维，可多选）、视图右对齐“添加状态”。
- 列：按 `order` 水平排列，每列宽 280px、可横向滚动；列头为色点 + 名称 + 数量 + 更多菜单（重命名、改色、删除）；列底“+ 添加任务”行内快速创建（仅标题，回车提交）。
- 任务卡：标题（最多两行）、截止日期（过期显示红色）、标签 chips、子任务进度 `2/4`、优先级色条。
- 拖拽：原生 HTML5 DnD，整卡可拖；拖动到目标列时高亮，放下后乐观更新并 `PATCH /api/tasks/:id`；失败回滚 + Toast。
- 键盘可达：卡片更多菜单提供“移动到…”子菜单，保证不依赖鼠标。
- 任务弹窗：标题、描述、状态、优先级、截止日期、标签多选、子任务清单（增删、勾选、排序）；保存后关闭并刷新列表。
- 删除状态列前提示“该列 X 个任务将迁移到待办”；删除任务需二次确认。

### 6.4 路线图
- 顶部时间轴：根据所有阶段的最早开始与最晚结束计算月份刻度；每个阶段一条彩色条，当前日期显示竖线与“今天”标记。
- 阶段卡片：名称、起止日期、目标问题、清单项（勾选即 `PATCH /api/phases/:id`，乐观更新）、行内“+ 添加功能或内容”、右上编辑/删除。
- 末尾虚线卡“+ 添加阶段”，打开表单（名称、起止日期、目标问题、初始清单）。
- 里程碑区：卡片显示名称、日期、状态（`已达成` / `x 天后`）、进度 `6/11`；“+ 添加里程碑”行内表单。
- 阶段日期重叠或结束早于开始时，表单内就地报错，不发请求。

### 6.5 日历
- 月视图：周一至周日表头，固定 6 行；非当月日期淡化；今天日期数字高亮描边。
- 事件来源：未完成任务（按 `dueDate`）+ 里程碑（按 `date`），两类用不同底色；每格最多显示 2 条，超出显示“+N”。
- 顶部：`‹ 2026年11月 ›`、今天按钮、说明文案；右侧面板显示选中日期（默认今天）的日程列表与“+ 日程”（创建带截止日期的任务）。
- 切换月份不重新拉全量数据，前端按已加载任务/里程碑过滤。

### 6.6 工时
- 左列：本周范围与合计、周一到周日柱状图（无记录显示 0 高度）、时间分布（按任务汇总，未关联任务归为“不关联任务”）。
- 中列：圆形刻度盘 + `HH:MM:SS`、关联任务下拉、“开始/暂停/结束”按钮、今天/本周/累计三个数字。
  - 计时器状态存于 Context，切换页面不中断；刷新后用 sessionStorage 中的开始时间续算。
  - 结束（或暂停后保存）时 `POST /api/projects/:id/time-entries`，小时数保留两位小数，备注默认“计时记录”。
  - 单次计时上限 12 小时，超过自动停止并提示。
- 右列：补记表单（日期、小时 0.1–24、做了什么可选）+ 记录列表（按天分组、可删除）。
- 本周口径为周一 00:00 至下周一 00:00，与后端一致。

### 6.7 文档
- 三栏：文档列表（搜索、`+ 新建文档`）、编辑区。
- 编辑区：标题行内编辑、Markdown 文本域、编辑/预览切换、右下角字数与最后编辑时间。
- 自动保存：停止输入 800ms 后 `PATCH /api/docs/:id`，保存中显示“保存中…”，成功显示“已保存”；失败保留内容并提示重试。
- 空状态：未选中时显示插画与“选择或新建一篇文档”；列表为空时引导新建。
- 删除文档需二次确认。

### 6.8 Bug 追踪
- 顶部：状态筛选 chips（全部/致命/严重/一般/轻微，带数量）、“Excel 导出”按钮（下载 `GET /api/projects/:id/bugs/export.csv`）、“+ 记录 Bug”。
- 统计卡 5 个：致命、严重、一般、轻微、已解决。
- 列表行：严重度色块图标、标题、描述截断、版本号、日期、严重度徽标、状态徽标（点击在待处理/已解决间切换）、更多菜单（编辑、删除）。
- 记录/编辑弹窗：标题（必填）、描述、复现步骤（多行）、版本号、严重度、状态、标题搜索防抖 300ms。

### 6.9 开发日志
- 左列表：搜索、日期、`+ 新建开发日志`。
- 右编辑区：标题、日期（默认今天）、演示/验收链接（URL 校验）、封面（点击选择/拖入/粘贴上传）、Markdown 正文、关联（任务/文档多选）、右上“AI 写”（打开 AI 抽屉并预填“根据最近完成的任务起草一篇开发日志”）。
- 自动保存同文档；右上角显示“修改会自动保存”。
- 删除日志需二次确认。

### 6.10 AI 助手
- 右侧抽屉宽 340px，按钮或 `F2` 开关，打开时主内容区右侧留白不遮挡。
- 内容：标题“AI 助手”、模型标签、收起按钮、说明文案、2–3 个快捷指令气泡、消息列表、输入框与“人工审核”开关。
- 回复逻辑：内置关键词匹配的本地文案（任务/日志/进度/空内容兜底），逐字渲染，**不发任何网络请求**。
- 关闭后保留本次会话消息在内存中，刷新即清空。

### 6.11 顶栏与用户
- 右侧头像：32px 圆形，渐变底色 + 姓名首字，旁边昵称与角色（屏幕宽度 <1280 时只显示头像）。
- 下拉菜单：个人资料（只读弹窗展示姓名/角色/邮箱）、重置演示数据（确认后 `POST /api/dev/reset`，清空所有查询缓存并跳转工作台）、退出登录（Toast：“演示环境不提供退出”）。
- 全局搜索：`Ctrl/Cmd + K` 打开 CommandPalette，输入 300ms 后调用 `GET /api/projects/:id/search`（无项目上下文时只搜项目名），回车跳转对应页面并高亮。

## 7. 数据层规范

### 7.1 请求封装
```ts
// api/client.ts
class ApiError extends Error { code: string; details?: unknown; status: number }
```
- `request<T>(path, init)`：自动带 `Content-Type: application/json`（FormData 除外）、解析 `{ error }` 抛 `ApiError`、非 2xx 一律抛错、`204` 返回 `undefined`。
- 不设置全局请求重试；查询重试 1 次，变更操作不重试。

### 7.2 查询键
| 键 | 用途 |
| --- | --- |
| `['me']` | 当前模拟用户 |
| `['projects']` | 项目列表 + 工作台统计 |
| `['project', id]` | 项目详情 |
| `['overview', id]` | 概览聚合 |
| `['tasks', id, filters]` | 任务列表 |
| `['statuses', id]` | 状态列 |
| `['phases', id]` / `['milestones', id]` | 路线图 |
| `['docs', id, q]` | 文档列表 |
| `['doc', docId]` | 文档详情 |
| `['devlogs', id, q]` | 日志列表 |
| `['bugs', id, filters]` | Bug 列表 |
| `['time', id, from, to]` | 工时记录 |
| `['search', id, q]` | 全局搜索 |

### 7.3 失效规则
- 任务增删改/移动：失效 `tasks`、`overview`、`projects`（待办数）、`search`。
- 状态列变更：失效 `statuses`、`tasks`、`overview`。
- Bug 变更：失效 `bugs`、`overview`。
- 文档/日志变更：失效对应列表与 `overview`；自动保存只更新详情缓存，不刷新列表（列表用标题与时间，另发一次轻量失效）。
- 项目创建/导入/删除：失效 `projects` 并跳转。
- 重置演示数据：`queryClient.clear()`。

### 7.4 其它约定
- 表单校验复用 `lib` 中的规则函数，错误就地展示；服务端 `details` 也映射到字段。
- 上传：`POST /api/uploads`（FormData），前端预校验类型与 2MB 大小。
- 所有列表渲染用 id 作 key；空数组渲染 EmptyState，不渲染空白容器。
- 时间统一 `dayjs(iso)` 展示；相对天数用 `lib/date.ts` 的 `daysUntil`，不散落计算。

## 8. 设计系统
| 令牌 | 值 |
| --- | --- |
| 背景 | `#FAF7F3` |
| 卡片 | `#FFFFFF`，边框 `#EAE4DA` |
| 主色 | `#E4552B`，悬停 `#C9481F`，浅底 `#FDF0EA` |
| 文字 | 主 `#2B2724` / 次 `#7A736B` / 弱 `#A9A29A` |
| 状态色 | 待办 `#C9C2B8`、进行中 `#5B8DEF`、待测试 `#E8A33D`、已完成 `#4FAE7C` |
| 严重度 | 致命 `#C93C3C`、严重 `#E4552B`、一般 `#E8A33D`、轻微 `#5B8DEF` |
| 圆角 | 卡片 14px、控件 10px、标签 999px |
| 阴影 | `0 1px 2px rgba(43,39,36,.04)`，仅弹窗用 `0 16px 40px rgba(43,39,36,.12)` |
| 间距 | 4 的倍数；页面内边距 32px，卡片内边距 16–20px，卡片间距 16px |
| 字体 | 系统字体栈 + 中文回退；页面标题 26/600，卡片标题 14/600，正文 14/400，辅助 12/400 |
| 布局 | 侧栏 260px、顶栏 64px、内容区最大 1280px 居中 |
| 动效 | 150ms `ease-out`；抽屉 200ms 位移；遵循 `prefers-reduced-motion` |

组件要求：Button（primary/secondary/ghost/danger，sm/md）、Tag（可选中态）、Modal（640px，Esc 关闭）、Drawer（右侧）、ProgressRing（SVG 描边动画）、Skeleton（行/卡两种）、Toast（顶部居中，3s 自动消失）。

## 9. 交互与可访问性
- 弹窗打开锁定滚动、焦点进入首个输入框、Tab 循环、Esc 关闭、点遮罩关闭（有未保存内容时二次确认）。
- 所有图标按钮有 `aria-label`；表单控件均有 label；颜色不作为唯一信息载体（状态同时带文字）。
- 快捷键：`Ctrl/Cmd + K` 搜索、`F2` AI 抽屉、`Esc` 关闭浮层。
- 拖拽必须提供菜单替代路径；按钮禁用态有 `disabled` 与提示。
- 1024–1920px 无横向滚动；<1024px 侧栏折叠为图标栏，内容区最小宽度 720px。

## 10. 测试方案

### 10.1 分层策略
| 层 | 工具 | 覆盖内容 |
| --- | --- | --- |
| 单元 | Vitest | `lib/date`（本周边界、相对天数）、`lib/progress`、`lib/csv`、`lib/avatar`、标签过滤与统计聚合纯函数 |
| 组件 | Vitest + RTL + msw | UserMenu 开合、Tag 选中、TaskCard 过期样式、MarkdownEditor 防抖保存、ConfirmDialog、EmptyState |
| 集成 | RTL + msw | Kanban 拖拽后调用 PATCH 并乐观更新；Bug 筛选 chips 请求参数正确 |
| E2E | Playwright（真实前后端） | 建项目、拖任务、记录 Bug、写文档、补记工时、重置数据 |

msw 的 handler 放在 `src/test/handlers.ts`，数据用固定 fixture，禁止在测试里访问真实网络。

### 10.2 E2E 用例（必须通过）
1. 工作台新建项目 → 提交后进入概览，侧栏显示项目名。
2. 任务页新建任务 → 从“待办”拖到“进行中” → 刷新页面仍在“进行中”，概览“正在运行”出现该任务。
3. Bug 页记录一条“严重”Bug → 统计卡与筛选计数 +1 → 点击状态切为已解决 → 已解决计数 +1。
4. 文档页新建文档 → 输入内容等待自动保存 → 刷新后内容与标题仍在。
5. 工时页补记 1.5 小时 → 本周合计与柱状图更新；重启后端后数据仍在。
6. 用户菜单重置演示数据 → 项目列表回到种子状态。

E2E 使用独立库 `backend/prisma/e2e.db`，`playwright.config.ts` 的 `webServer` 同时拉起前后端，并在启动前执行 `db:reset`（通过环境变量 `DATABASE_URL` 指向 e2e 库）。

### 10.3 回归清单（手动）
- [ ] 9 个路由直接刷新均正常，无白屏。
- [ ] 概览四张统计卡与列表页数据一致。
- [ ] 空状态：新项目无任务/Bug/文档/日志时有引导。
- [ ] 1280×800 与 1920×1080 无横向滚动、侧栏与顶栏固定。
- [ ] 所有弹窗 Esc 可关，输入校验有就地提示。
- [ ] 头像菜单三项可用，重置后数据恢复。
- [ ] 控制台无报错、无 404 图片、无 React key 警告。

### 10.4 门槛
- `npm run typecheck -w frontend`、`npm run lint`、`npm run test`、`npm run build` 全部通过。
- 单测覆盖率：`lib/` ≥ 80%，核心组件有渲染与交互断言；E2E 6 条全绿。

## 11. 最终效果
打开 `http://localhost:5173` 后：
- 米白底色、白色卡片、橙色主色的工作台，顶部右侧固定显示模拟用户头像与昵称；点击可开合菜单。
- 项目卡片带封面与进度，点进去进入带左侧导航的项目工作区，五个核心制作模块（任务/路线图/日历/工时）与三个记录模块（文档/Bug/开发日志）全部可用。
- 任务可拖拽、路线图清单可勾选、日历能看到截止任务、工时计时器可跑、Markdown 可写并自动保存，所有改动刷新与重启服务后均保留。
- 每个页面都有加载态、空状态与错误提示；1024–1920px 布局稳定，无控制台报错。
- 除截图所示模块外不出现多余入口；AI 助手为本地模拟，点击即开，不联网。

## 12. 提交前检查
```bash
npm run typecheck -w frontend
npm run lint
npm run test -w frontend
npm run build -w frontend
```
提交信息说明改动的页面与对应接口，跨端字段变更需同时贴出 backend 变更。
