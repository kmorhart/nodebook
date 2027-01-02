import { queryOptions } from '@tanstack/react-query';
import type { WorkspaceEntry } from '../config/types';


const userUrl = import.meta.env.VITE_USER_URL;

export async function fetchWorkspaces(): Promise<WorkspaceEntry[]> {
  const response = await fetch(userUrl + '/workspaces', {
    method: 'GET',
    credentials: 'include',
  })

  if (!response.ok && response.status !== 401) throw new Error('Cannot fetch workspaces. Please try again later.')

  const { data } = await response.json()
  
  return data
}

export const workspacesQueryOptions = queryOptions({
  queryKey: ['user', 'workspaces'],
  queryFn: fetchWorkspaces,
  staleTime: 15 * 60 * 1000,
  refetchOnWindowFocus: true,
  refetchInterval: 10 * 60 * 1000,
})

export async function fetchNewWorkspace(): Promise<WorkspaceEntry> {
  const response = await fetch(userUrl + '/workspace/new', {
    method: 'GET',
    credentials: 'include',
  })

  if (!response.ok) throw new Error('Cannot create workspace. Please try again later.')

  const { data } = await response.json()
  
  return data
}

export const newWorkspaceMutationOptions = {
  mutationFn: () => fetchNewWorkspace(),
}