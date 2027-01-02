import { useLoaderData } from 'react-router'
import type { verify } from '../utils/loaders'

export default function Verify() {
    const { success } = useLoaderData<typeof verify>()

    return (
        <p>
            {success
                ? 'Your account has been verified. You can now log in.'
                : 'Your account could not be verified. The link may have expired.'}
        </p>
    )
}