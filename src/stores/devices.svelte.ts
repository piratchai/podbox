// PodBox — Device state store
// Manages connected iPod devices across the app using Svelte stores

import { writable } from 'svelte/store';

export interface IpodDevice {
  id: string;
  serial_number: string;
  model: string;
  model_suffix: string;
  capacity: number;
  remain_capacity: number;
  disk_letter: string;
  manufacture: string;
  color: string;
  support_thai_lang: boolean;
  support_tts: boolean;
  year: number;
}

export const devices = writable<IpodDevice[]>([]);
export let selectedDeviceId: string | null = $state(null);

export const selectedDevice = $derived(
  devices.subscribe(d => {
    if (selectedDeviceId) {
      return d.find(dev => dev.id === selectedDeviceId);
    }
    return null;
  }) ?? null
);

export function setSelectedDevice(id: string | null) {
  selectedDeviceId = id;
}

export function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + units[i];
}
