// PodBox — Shared app state (Svelte 5 runes)
import { writable } from 'svelte/store';
import type { IpodDevice } from './devices.svelte';

// Tab navigation
export const activeTab = writable('dashboard');

// Devices list from backend
export const deviceList = writable<IpodDevice[]>([]);

// Selected device ID
export const selectedDeviceId = writable<string | null>(null);
