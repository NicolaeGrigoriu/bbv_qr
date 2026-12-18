export interface QrCode {
    id: number;
    url: string;
    label: string | null;
    is_public: boolean;
    created_at: string;
}
