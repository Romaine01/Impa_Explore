import type { Role } from '../lib/auth'
import GuideWorkspacePage from './guide/GuideWorkspacePage'
import TouristWorkspacePage from './tourist/TouristWorkspacePage'

type WorkspaceRole = Exclude<Role, 'admin'>

export default function WorkspacePage({ title, role }: { title: string; role: WorkspaceRole }) {
  if (role === 'guide') return <GuideWorkspacePage title={title} />
  return <TouristWorkspacePage title={title} />
}
