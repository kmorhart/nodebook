import { createBrowserRouter, Navigate } from 'react-router'
import PublicLayout from '../layouts/PublicLayout'
import ProtectedLayout from '../layouts/ProtectedLayout'
import { verifySession } from '../utils/middleware'
import { logout, verify } from '../utils/loaders'
import Login from '../pages/Login'
import Register from '../pages/Register'
import Verify from '../pages/Verify'
import Canvas from '../components/Canvas'
import Landing from '../components/Landing'


export let router = createBrowserRouter([
    {
        path: '/',
        children: [
            { middleware: [verifySession], element: <PublicLayout />, children: [
                { path: 'login', element: <Login /> },
                { path: 'register', element: <Register /> },
                { path: 'logout', loader: logout, element: <Navigate to="/login" /> },
                { path: 'verify/:token', loader: verify, element: <Verify /> }
            ]},
            { middleware: [verifySession], element: <ProtectedLayout />, children: [
                { path: 'home', element: <Landing /> },
                { path: 'workspace/:workspaceId', element: <Canvas /> },
            ]},
        ]
    },
    { path: '*', element: <Navigate to="/home" /> }
])