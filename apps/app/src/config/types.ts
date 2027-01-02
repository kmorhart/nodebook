export type Config = {
    darkMode: boolean;
    sidebarOpen: boolean;
    toolbarCategory?: string;
}

export type ConfigContextValue = {
  config: Config;
  toggleDarkMode: () => void;
  toggleSidebar: () => void;
  setToolbarCategory: (category: string) => void;
  updateConfig: (partial: Partial<Config>) => void;
};

export type ToolbarState = {
    [key: string]: {
        [key: string]: string
    }
}

export type Me = {
    uuid: string;
    username: string;
    email: string;
    isActive: boolean;
    isVerified: boolean;
    createdAt: Date;
}

export type WorkspaceEntry = {
    refUuid: string;
    title: string;
    description: string;
    owner: string;
}

export type Workspace = {
    refUuid: string;
    visible: boolean;
    title: string;
    description: string;
    owner: string;
    createdAt: Date;
    updatedAt: Date;
    config: {
        [key: string]: any;
    };
    data: {
        [key: string]: any;
    };
}