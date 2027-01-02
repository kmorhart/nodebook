import { Navigate, Outlet } from "react-router";
import { useSuspenseQuery } from "@tanstack/react-query";
import { sessionQueryOptions } from "../query/authQueries";
import Sidebar from "../components/Sidebar";
import Toolbar from "../components/Toolbar";
import styles from './ProtectedLayout.module.css';
import Prompter from "../components/Prompter";
import Logo from "../components/Logo";


export default function ProtectedLayout() {
    const { isError } = useSuspenseQuery(sessionQueryOptions);
    
    if (isError) {
        return <Navigate to="/login" />
    }
    return (
        <div className={styles.layout}>
            <Logo />
            <Toolbar/>
            <Sidebar/>
            <Outlet/>
            <Prompter/>
        </div>
    )
}