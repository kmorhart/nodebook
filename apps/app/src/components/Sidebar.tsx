import { useSuspenseQuery, useMutation } from "@tanstack/react-query";
import { newWorkspaceMutationOptions, workspacesQueryOptions } from "../query/userQueries";
import { useConfig } from '../config/config';
import styles from './Sidebar.module.css';
import * as Icons from '../components/icons'
import { useMemo } from 'react';
import { useNavigate } from 'react-router';
import type { WorkspaceEntry } from '../config/types';

export default function Sidebar() {
    const { config, toggleSidebar } = useConfig();

    const navigate = useNavigate();

    const { data } = useSuspenseQuery(workspacesQueryOptions);
    
    const { mutateAsync } = useMutation(newWorkspaceMutationOptions);

    return (
        <aside className={styles.sidebar}>
            {useMemo(() => <nav className={styles['sidebar-nav']} style={config.sidebarOpen ? { width: '14.444rem' } : { width: '2.2222rem' }}>
                <div className={styles['sidebar-header']}>
                    <button className={styles['sidebar-button']} onClick={() => toggleSidebar()}>
                        <Icons.PanelLeft />
                    </button>
                    <button className={styles['sidebar-button']} onClick={async () => {
                        const newWorkspace = await mutateAsync();

                        return navigate('/workspace/' + newWorkspace.refUuid + '/');
                    }}>
                        <Icons.Plus />
                    </button>
                </div>
                <div className={styles['sidebar-workspaces']}>
                    {data.map((workspace: any) => (
                        <SidebarEntry key={workspace.refUuid} workspace={workspace} />
                    ))}
                </div>
                <div className={styles['sidebar-footer']}>
                    <button className={styles['sidebar-button']}>
                        <Icons.Settings />
                    </button>
                    <button className={styles['sidebar-button']}>
                        <Icons.User style={{stroke: "#4e88ce"}} />
                    </button>
                    <button className={styles['sidebar-button']}>
                        <Icons.LogOut style={{stroke: "#ce4e4e"}} onClick={() => {navigate('/logout')}} />
                    </button>
                </div>
            </nav>, [config.sidebarOpen, config.darkMode])}
        </aside>
    )
}

function SidebarEntry({ workspace }: { workspace: WorkspaceEntry }) {
    const { config } = useConfig();

    const navigate = useNavigate();

    return (
        <div className={styles['sidebar-workspace']}>
            <button className={styles['sidebar-button']} title={workspace.description} onClick={() => {navigate('/workspace/' + workspace.refUuid + '/')}} >
                <Icons.Circle style={{transform: 'scale(0.55)'}}/>
                {config.sidebarOpen ? <span className={styles['sidebar-workspace-title']}>
                    {workspace.title}
                </span> : null}
            </button>
            {config.sidebarOpen ? <button className={styles['sidebar-button']} title={workspace.description} >
                <Icons.Ellipsis style={{transform: 'scale(0.75)'}}/>
            </button> : null}
        </div>
    )
}