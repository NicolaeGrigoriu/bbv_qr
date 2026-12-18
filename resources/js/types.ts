export interface User {
    id: number;
    name: string;
    email: string;
}

export interface QrCode {
    id: number;
    url: string;
    label: string | null;
    created_at: string;
}

export interface SharedProps {
    [key: string]: unknown;
    name: string;
    auth: { user: User | null };
}
