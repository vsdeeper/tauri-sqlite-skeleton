import type { StartupPrefsDto } from '@/lib/api/bindings/StartupPrefsDto';
import { STARTUP_PREFS_DEFAULT } from '@/lib/api/bindings/startupPrefsDefault';

export type StartupPrefs = StartupPrefsDto;

/** 默认值以 Rust StartupPrefsDto::default 为准，由 cargo test 生成 */
export const DEFAULT_STARTUP_PREFS: StartupPrefs = STARTUP_PREFS_DEFAULT;
