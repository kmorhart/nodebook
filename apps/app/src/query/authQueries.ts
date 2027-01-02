import { queryOptions } from '@tanstack/react-query';
import { queryClient } from './queryClient';
import type { Me } from '../config/types';


const authUrl = import.meta.env.VITE_AUTH_URL;

export async function fetchRegister(email: string, username: string, password: string): Promise<Me> {
  const response = await fetch(authUrl + '/register', {
    method: 'POST',
    credentials: 'include',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ email, username, password }),
  })

  if (!response.ok) throw new Error('An error occurred while creating the account. Please try again.')

  const { data } = await response.json()

  queryClient.setQueryData(['auth', 'session'], data.uuid)
  queryClient.setQueryData(['auth', 'me'], data)
  
  return data
}

export const registerMutateOptions = {
  mutationFn: (credentials: { username: string; email: string; password: string }) =>
    fetchRegister(credentials.email, credentials.username, credentials.password),
}

export async function fetchLogin(identifier: string, password: string): Promise<Me> {
  const response = await fetch(authUrl + '/login', {
    method: 'POST',
    credentials: 'include',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ identifier, password }),
  })

  if (!response.ok) throw new Error('An error occurred while logging in. Please check your credentials and try again.')

  const { data } = await response.json()

  queryClient.setQueryData(['auth', 'session'], data.uuid)
  queryClient.setQueryData(['auth', 'me'], data)
  
  return data
}

export const loginMutateOptions = {
  mutationFn: (credentials: { identifier: string; password: string }) =>
    fetchLogin(credentials.identifier, credentials.password),
}

export async function fetchVerify(token: string): Promise<boolean> {
  const response = await fetch(authUrl + '/verify/' + token, {
    method: 'POST',
  })
  
  if (!response.ok) return false

  return true
}

export const verifyMutationOptions = {
  mutationFn: (token: string) => fetchVerify(token),
  retry: false
}

export async function fetchSession(): Promise<string | null> {
  const response = await fetch(authUrl + '/session', {
    method: 'GET',
    credentials: 'include',
  })

  if (response.status === 401 || response.status === 403) {
    return null
  }

  if (!response.ok) {
    throw new Error('Failed to fetch session')
  }

  const { data } = await response.json()
  
  return data
}

export const sessionQueryOptions = queryOptions({
  queryKey: ['auth', 'session'],
  queryFn: fetchSession,
  staleTime: 30 * 60 * 1000,
  refetchOnWindowFocus: false,
  refetchInterval: 30 * 60 * 1000,
  retry: true
})

async function fetchMe(): Promise<Me> {
  const response = await fetch(authUrl + '/me', {
    method: 'GET',
    credentials: 'include',
  })

  if (!response.ok) throw new Error('Not authenticated')

  const { data } = await response.json()
  
  return data
}

export const meQueryOptions = queryOptions({
  queryKey: ['auth', 'me'],
  queryFn: fetchMe,
  staleTime: 10 * 60 * 1000,
})

async function fetchLogout() {
  const response = await fetch(authUrl + '/logout', {
    method: 'POST',
    credentials: 'include',
  })

  if (!response.ok && response.status !== 401) {
    throw new Error('Failed to log out')
  }
}

export const logoutMutationOptions = {
  mutationFn: () => fetchLogout(),
  onSuccess: async () => {
    queryClient.setQueryData(sessionQueryOptions.queryKey, null);

    await queryClient.cancelQueries();
    queryClient.clear();
  }
}