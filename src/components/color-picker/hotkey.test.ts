import { describe, expect, it } from 'vitest';
import { eventToAccelerator, formatAcceleratorForDisplay } from './hotkey';

function keyEvent(
  partial: Partial<KeyboardEvent> & Pick<KeyboardEvent, 'key' | 'code'>,
): KeyboardEvent {
  return {
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    shiftKey: false,
    ...partial,
  } as KeyboardEvent;
}

describe('hotkey helpers', () => {
  it('录制 Ctrl+Shift+C 为 CommandOrControl+Shift+C', () => {
    const accelerator = eventToAccelerator(
      keyEvent({ key: 'c', code: 'KeyC', ctrlKey: true, shiftKey: true }),
    );
    expect(accelerator).toBe('CommandOrControl+Shift+C');
  });

  it('无修饰键时拒绝单键', () => {
    expect(eventToAccelerator(keyEvent({ key: 'c', code: 'KeyC' }))).toBeNull();
  });

  it('展示时把 CommandOrControl 显示为 Ctrl', () => {
    expect(formatAcceleratorForDisplay('CommandOrControl+Shift+C')).toBe('Ctrl+Shift+C');
  });
});
