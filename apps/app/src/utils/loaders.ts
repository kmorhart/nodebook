import { logoutMutationOptions, sessionQueryOptions, verifyMutationOptions } from '../query/authQueries'
import { type LoaderFunctionArgs } from 'react-router'
import { queryClient } from '../query/queryClient';

export async function logout({}: LoaderFunctionArgs) {
    try {
        await logoutMutationOptions.mutationFn()
        logoutMutationOptions.onSuccess?.()
    } catch (error) {
        queryClient.setQueryData(sessionQueryOptions.queryKey, null);
        await queryClient.cancelQueries();
        queryClient.clear();
    }

    return { success: true }
}


export async function verify({ params }: LoaderFunctionArgs) {
    const token = params.token

    if (!token) {
        throw new Response('Missing verification token', { status: 400 })
    }

    try {
        const success = await verifyMutationOptions.mutationFn(token);
        return {success: success}
    } catch {
        return { success: false }
    }
}