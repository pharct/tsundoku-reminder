export interface User {
    id: number;
    name: string;
    email: string;
}

export interface Tag {
    id: number;
    name: string;
}

export interface Bookmark {
    id: number;
    url: string;
    title: string | null;
    note: string | null;
    read_at: string | null;
    created_at: string;
    tags?: Tag[];
}
