import { invoke } from '@tauri-apps/api/core';

export type About = { version: string; host: string; is_sample: boolean };

export type Scan = {
    schema: number;
    scanner_version: string;
    cpu: { name: string };
    gpus: { name: string; vendor_id: number; device_id: number; subsystem_id: number; vram_mb: number }[];
    motherboard: { manufacturer: string; product: string };
    rams: {
        capacity_gb: number;
        type: string | null;
        speed: number | null;
        configured_speed: number | null;
        manufacturer: string | null;
        part_number: string | null;
    }[];
    fingerprint: string | null;
};

export type SendError =
    | 'offline'
    | 'rate_limited'
    | 'outdated'
    | 'rejected'
    | 'unavailable'
    | 'browser'
    | 'no_scan';

export const about = () => invoke<About>('about');

/** Reads the hardware. Rejects with a message to show. */
export const scanHardware = () => invoke<Scan>('scan_hardware');

/** Sends the last scan and opens its page. Rejects with a `SendError`. */
export const continueInBrowser = () => invoke<void>('continue_in_browser');
