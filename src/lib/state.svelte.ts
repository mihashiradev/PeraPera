import { getSettings, saveSettings } from './api';
import { t, type Ui } from './i18n.svelte';

export type Mode = 'double' | 'hold' | 'toggle' | 'combo';
export type Anchor = 'top-left' | 'top' | 'top-right' | 'bottom-left' | 'bottom' | 'bottom-right';
export type Wave = 'bars' | 'line' | 'dots';

/** Mirrors `Settings` in src-tauri/src/settings.rs. */
export type Settings = {
  ui: Ui;
  mode: Mode;
  keys: Record<Mode, string[]>;
  interval: number;
  anchor: Anchor;
  wave: Wave;
  showText: boolean;
  autoDetect: boolean;
  language: string;
  ignored: string[];
  insert: 'live' | 'sentence';
  microphone: string;
  silence: number;
  lowCpu: boolean;
};

export const settings = $state<Settings>({
  ui: 'en',
  mode: 'double',
  keys: { double: ['ctrl'], hold: ['ctrl_right'], toggle: ['f9'], combo: ['ctrl', 'shift', 'space'] },
  interval: 300,
  anchor: 'top',
  wave: 'bars',
  showText: true,
  autoDetect: true,
  language: 'en',
  ignored: [],
  insert: 'live',
  microphone: '',
  silence: 0,
  lowCpu: false,
});

export const problem = $state({ text: '' });

/** Loads settings, then saves every change. Call while a component initializes. */
export function connectSettings() {
  let saved = '';
  getSettings().then((loaded) => {
    if (loaded) Object.assign(settings, loaded);
    saved = JSON.stringify(settings);
  });
  $effect(() => {
    const now = JSON.stringify(settings);
    if (!saved || now === saved) return;
    // A slider changes dozens of times a second, the file should not.
    const id = setTimeout(() => {
      saved = now;
      saveSettings(JSON.parse(now)).catch((e) => (problem.text = `${t().saveFailed}: ${e}`));
    }, 150);
    return () => clearTimeout(id);
  });
}
