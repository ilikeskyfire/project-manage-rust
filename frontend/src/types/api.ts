export interface User {
  id: string
  name: string
  jobTitle: string
  email: string
  avatarColor: string
}

export interface UserSummary {
  id: string
  name: string
  jobTitle: string
  avatarColor: string
}

export interface UserListResponse {
  items: UserSummary[]
}

export interface Organization {
  id: string
  name: string
  ownerId: string
}

export interface OrgPosition {
  id: string
  organizationId: string
  name: string
  order: number
}

export interface OrgMember {
  id: string
  userId: string
  positionId: string
  positionName: string
  name: string
  jobTitle: string
  email: string
  avatarColor: string
}

export interface MyOrganization {
  organization: Organization
  position: OrgPosition
}

export interface OrgPositionListResponse {
  items: OrgPosition[]
}

export interface OrgMemberListResponse {
  items: OrgMember[]
}

export type MemberRole = 'admin' | 'developer' | 'tester' | 'product'

export interface ProjectMember {
  id: string
  projectId: string
  userId: string
  role: MemberRole
  name: string
  jobTitle: string
  avatarColor: string
}

export interface MemberListResponse {
  items: ProjectMember[]
}

export type ProjectType = 'web' | 'mobile' | 'desktop' | 'backend' | 'data' | 'tool' | 'ai' | 'other'
export type TechStack =
  | 'react'
  | 'vue'
  | 'nextjs'
  | 'node'
  | 'java'
  | 'go'
  | 'python'
  | 'dotnet'
  | 'flutter'
  | 'other'
export type Platform =
  | 'web'
  | 'windows'
  | 'macos'
  | 'ios'
  | 'android'
  | 'linux'
  | 'docker'
  | 'miniprogram'

export interface Project {
  id: string
  name: string
  tagline: string
  description: string
  logo: string | null
  cover: string
  types: ProjectType[]
  stacks: TechStack[]
  platforms: Platform[]
  openTaskCount?: number
  progress?: number
  createdAt: string
  updatedAt: string
}

export interface ProjectSummary {
  projectCount: number
  openTaskCount: number
  docCount: number
}

export interface ProjectListResponse {
  items: Project[]
  summary: ProjectSummary
}

export interface CreateProjectInput {
  name: string
  tagline: string
  description: string
  logo: string | null
  cover: string
  types: ProjectType[]
  stacks: TechStack[]
  platforms: Platform[]
}

export type TaskPriority = 'low' | 'medium' | 'high'

export interface SubTask {
  id: string
  title: string
  done: boolean
  order: number
}

export interface Task {
  id: string
  projectId: string
  statusId: string
  title: string
  description: string
  priority: TaskPriority
  labels: string[]
  dueDate: string | null
  assigneeId: string | null
  completedAt: string | null
  createdAt: string
  updatedAt: string
  subtasks: SubTask[]
}

export interface TaskStatus {
  id: string
  projectId: string
  name: string
  color: string
  order: number
  isDone: boolean
}

export interface TaskListResponse {
  items: Task[]
}

export interface StatusListResponse {
  items: TaskStatus[]
}

export interface OverviewCurrentPhase {
  id: string
  name: string
  goalQuestion: string
  startDate: string
  endDate: string
  daysLeft: number
  itemsDone: number
  itemsTotal: number
}

export interface OverviewStats {
  openTasks: number
  weekDone: number
  openBugs: number
  weekHours: number
}

export interface Overview {
  project: { id: string; name: string; tagline: string; types: string[]; stacks: string[]; platforms: string[] }
  currentPhase: OverviewCurrentPhase | null
  stats: OverviewStats
  runningTasks: { id: string; title: string; dueDate: string | null; labels: string[]; statusName: string }[]
  pendingBugs: { id: string; title: string; severity: string; version: string }[]
  recentActivities: { id: string; type: string; title: string; at: string }[]
  dueSoon: { id: string; title: string; dueDate: string | null }[]
  latestDevlog: { id: string; title: string; date: string; excerpt: string } | null
}

export interface PhaseItem {
  id: string
  title: string
  done: boolean
  order: number
}

export interface Phase {
  id: string
  projectId: string
  name: string
  goalQuestion: string
  startDate: string
  endDate: string
  order: number
  items: PhaseItem[]
}

export interface Milestone {
  id: string
  projectId: string
  phaseIds: string[]
  title: string
  date: string
  doneAt: string | null
  doneCount: number | null
  totalCount: number | null
  order: number
}

export interface PhaseListResponse {
  items: Phase[]
}

export interface MilestoneListResponse {
  items: Milestone[]
}

export interface Doc {
  id: string
  projectId: string
  title: string
  content: string
  createdAt: string
  updatedAt: string
}

export interface TimeEntry {
  id: string
  projectId: string
  taskId: string | null
  date: string
  hours: number
  note: string
  createdAt: string
}

export interface DocListResponse {
  items: Doc[]
}

export interface TimeEntryListResponse {
  items: TimeEntry[]
}

export type BugSeverity = 'critical' | 'major' | 'normal' | 'minor'
export type BugStatus = 'open' | 'in_progress' | 'pending_accept' | 'resolved'

export interface Bug {
  id: string
  projectId: string
  title: string
  description: string
  version: string
  severity: BugSeverity
  status: BugStatus
  createdAt: string
  resolvedAt: string | null
  taskId: string | null
  assigneeId: string | null
  reporterId: string | null
}

export interface DevLog {
  id: string
  projectId: string
  title: string
  date: string
  link: string
  cover: string | null
  content: string
  relatedIds: string[]
  createdAt: string
  updatedAt: string
}

export interface BugListResponse {
  items: Bug[]
}

export interface DevLogListResponse {
  items: DevLog[]
}

export type VersionStatus = 'active' | 'released'

export interface Version {
  id: string
  projectId: string
  name: string
  releaseDate: string | null
  status: VersionStatus
  createdAt: string
}

export interface VersionListResponse {
  items: Version[]
}

export interface Notification {
  id: string
  userId: string
  actorId: string | null
  type: string
  title: string
  content: string
  link: string
  readAt: string | null
  createdAt: string
}

export interface NotificationListResponse {
  items: Notification[]
  unreadCount: number
}
