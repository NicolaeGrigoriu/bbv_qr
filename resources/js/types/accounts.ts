export interface User {
    id: number;
    name: string;
    email: string;
    telegram_chat_id: number | null;
}

export interface SharedProps {
    [key: string]: unknown;
    name: string;
    auth: { user: User | null };
}
