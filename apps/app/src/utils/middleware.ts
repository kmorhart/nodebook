import { redirect, type MiddlewareFunction } from 'react-router';
import { queryClient } from '../query/queryClient';
import { sessionQueryOptions } from '../query/authQueries';

export const verifySession: MiddlewareFunction = async (args, next) => {
    const isAuthPage = args.request.url.includes('/login') || args.request.url.includes('/register') || args.request.url.includes('/verify');

    try {
        const userUuid = await queryClient.query(sessionQueryOptions);

        if(!isAuthPage && !userUuid) return redirect("/login");
        if(isAuthPage && userUuid) return redirect("/home");

        return await next();
    } catch (error) {
        console.log('Error verifying session:', error);
        if (isAuthPage) return await next()
        
        return redirect("/login");
    }
}