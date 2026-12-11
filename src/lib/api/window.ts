import { getCurrentWindow } from '@tauri-apps/api/window';
import type { ResolvedThemeMode } from '@/types/theme';

/** 同步系统标题栏明暗：null 交给系统跟随，非 Tauri 环境（dev:web）静默跳过 */
export async function setWindowTheme(theme: ResolvedThemeMode | null): Promise<void> {
  try {
    await getCurrentWindow().setTheme(theme);
  } catch {
    // 浏览器预览没有 Tauri 窗口，标题栏无需同步
  }
}
