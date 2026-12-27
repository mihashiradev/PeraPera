// Rust commands. A plain browser (npm run dev) has none, so it shows the UI with default settings.
import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { Settings } from './state.svelte';

export type Pack = { id: string; langs: string[]; size: number; bundled: boolean; ready: boolean };
export type Microphone = { id: string; name: string };
export type Captured = { keys: string[]; done: boolean };

const call = <T>(name: string, args: Record<string, unknown>, fallback: T): Promise<T> =>
  isTauri() ? invoke<T>(name, args) : Promise.resolve(fallback);
const on = <T>(name: string, fn: (payload: T) => void): Promise<UnlistenFn> =>
  isTauri() ? listen<T>(name, (e) => fn(e.payload)) : Promise.resolve(() => {});

export const getSettings = () => call<Settings | null>('get_settings', {}, null);
export const saveSettings = (settings: Settings) => call<void>('save_settings', { settings }, undefined);
export const captureKey = (value: boolean) => call<void>('capture_key', { on: value }, undefined);
export const onCapture = (fn: (c: Captured) => void) => on('capture', fn);
export const previewOverlay = (value: boolean) => call<void>('preview_overlay', { on: value }, undefined);
export const microphones = () => call<Microphone[]>('microphones', {}, []);

export const models = () =>
  call<Pack[]>('model_list', {}, [
    { id: 'en-ru-uk', langs: ['ru', 'en', 'uk'], size: 33400935, bundled: true, ready: true },
    { id: 'en-es-it-pt', langs: ['es', 'it', 'pt'], size: 32201841, bundled: false, ready: false },
    { id: 'fr-de', langs: ['fr', 'de'], size: 32274593, bundled: false, ready: false },
    { id: 'pl-cs-sk', langs: ['pl', 'cs', 'sk'], size: 31813790, bundled: false, ready: false },
    { id: 'tr-az', langs: ['tr', 'az'], size: 31313514, bundled: false, ready: false },
    { id: 'kk-ky', langs: ['kk', 'ky'], size: 37766871, bundled: false, ready: false },
    { id: 'zh', langs: ['zh-Hans'], size: 37248441, bundled: false, ready: false },
    { id: 'ja', langs: ['ja'], size: 38764152, bundled: false, ready: false },
  ]);
export const downloadModel = (id: string) => call<void>('download_model', { id }, undefined);
export const deleteModel = (id: string) => call<void>('delete_model', { id }, undefined);
export const onDownload = (fn: (id: string, percent: number) => void) =>
  on<[string, number]>('download', ([id, percent]) => fn(id, percent));

export const accessibility = (ask: boolean) => call('accessibility', { ask }, true);

/** `null` where running as administrator makes no difference. */
export const elevated = () => call<boolean | null>('elevated', {}, false);
export const restartElevated = () => call<boolean>('restart_elevated', {}, false);

export const autostart = {
  get: () => call('plugin:autostart|is_enabled', {}, false),
  set: (value: boolean) => call<void>(`plugin:autostart|${value ? 'enable' : 'disable'}`, {}, undefined),
};
