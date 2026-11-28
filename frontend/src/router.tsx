import { lazy } from 'react'
import { createBrowserRouter, Navigate } from 'react-router-dom'

const Workspace = lazy(() => import('./pages/Workspace'))
const Org = lazy(() => import('./pages/Org'))
const ProjectLayout = lazy(() => import('./pages/project/ProjectLayout'))
const Overview = lazy(() => import('./pages/project/Overview'))
const Tasks = lazy(() => import('./pages/project/Tasks'))
const Roadmap = lazy(() => import('./pages/project/Roadmap'))
const Versions = lazy(() => import('./pages/project/Versions'))
const Calendar = lazy(() => import('./pages/project/Calendar'))
const Time = lazy(() => import('./pages/project/Time'))
const Docs = lazy(() => import('./pages/project/Docs'))
const Bugs = lazy(() => import('./pages/project/Bugs'))
const BugNew = lazy(() => import('./pages/project/BugNew'))
const BugDetail = lazy(() => import('./pages/project/BugDetail'))
const Devlogs = lazy(() => import('./pages/project/Devlogs'))

export const router = createBrowserRouter([
  { path: '/', element: <Workspace /> },
  { path: '/org', element: <Org /> },
  {
    path: '/p/:projectId',
    element: <ProjectLayout />,
    children: [
      { index: true, element: <Navigate to="overview" replace /> },
      { path: 'overview', element: <Overview /> },
      { path: 'tasks', element: <Tasks /> },
      { path: 'roadmap', element: <Roadmap /> },
      { path: 'versions', element: <Versions /> },
      { path: 'calendar', element: <Calendar /> },
      { path: 'time', element: <Time /> },
      { path: 'docs', element: <Docs /> },
      { path: 'bugs', element: <Bugs /> },
      { path: 'bugs/new', element: <BugNew /> },
      { path: 'bugs/:bugId', element: <BugDetail /> },
      { path: 'devlogs', element: <Devlogs /> },
    ],
  },
  { path: '*', element: <Navigate to="/" replace /> },
])
