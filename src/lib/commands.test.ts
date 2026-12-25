import { beforeEach, describe, expect, it } from 'vitest';
import { assignShortcut, command, commandForCombo, comboOf, handleKey, keysOf, removeShortcut, resetShortcuts } from './commands';
import { isLinux, isMac } from './platform';
import { settings } from './state/settings.svelte';

const key = (init: Partial<KeyboardEvent>) =>
  ({ metaKey: false, ctrlKey: false, altKey: false, shiftKey: false, key: '', code: '', preventDefault: () => {}, ...init }) as KeyboardEvent;

describe('keymap', () => {
  beforeEach(() => resetShortcuts());

  it('has the classic function key defaults', () => {
    expect(commandForCombo('F5')?.id).toBe('copy');
    expect(commandForCombo('F7')?.id).toBe('mkdir');
    expect(commandForCombo('Alt+F7')?.id).toBe('search');
  });

  it('reassigns a combo and removes it from the previous command', () => {
    assignShortcut('move', 'F5');
    expect(commandForCombo('F5')?.id).toBe('move');
    expect(keysOf(command('move'))[0]).toBe('F5');
    expect(keysOf(command('copy'))).not.toContain('F5');
    expect(settings.keymap.copy).toEqual([]);
  });

  it('removes and resets shortcuts', () => {
    removeShortcut('mkdir', 'F7');
    expect(commandForCombo('F7')).toBeUndefined();
    resetShortcuts('mkdir');
    expect(commandForCombo('F7')?.id).toBe('mkdir');
  });

  it('resolves Ctrl shortcuts to Mod bindings on Windows/Linux', () => {
    if (isMac) return;
    const ctrlF3 = comboOf(key({ ctrlKey: true, key: 'F3', code: 'F3' }));
    expect(ctrlF3).toBe('Mod+F3');
    expect(commandForCombo(ctrlF3)?.id).toBe('sortName');
    expect(commandForCombo('Ctrl+F3')?.id).toBe('sortName');
    expect(commandForCombo('Mod+F4')?.id).toBe('sortExt');
    expect(commandForCombo('Mod+F5')?.id).toBe('sortDate');
    expect(commandForCombo('Mod+F6')?.id).toBe('sortSize');
  });

  it('puts the Linux sort shortcuts on Ctrl+Alt+1–4 to avoid KDE desktop switching', () => {
    if (!isLinux) return;
    expect(keysOf(command('sortName'))[0]).toBe('Mod+Alt+1');
    expect(keysOf(command('sortExt'))[0]).toBe('Mod+Alt+2');
    expect(keysOf(command('sortDate'))[0]).toBe('Mod+Alt+3');
    expect(keysOf(command('sortSize'))[0]).toBe('Mod+Alt+4');
    expect(commandForCombo('Mod+Alt+1')?.id).toBe('sortName');
    expect(commandForCombo('Mod+Alt+2')?.id).toBe('sortExt');
    expect(commandForCombo('Mod+Alt+3')?.id).toBe('sortDate');
    expect(commandForCombo('Mod+Alt+4')?.id).toBe('sortSize');
  });

  it('normalizes key events (letters by layout, digits by position)', () => {
    expect(comboOf(key({ key: 'F5', code: 'F5' }))).toBe('F5');
    expect(comboOf(key({ key: '+', code: 'Digit1', shiftKey: false }))).toBe('1');
    expect(comboOf(key({ key: 'z', code: 'KeyY' }))).toBe('Z');
    expect(comboOf(key({ key: 'å', code: 'KeyA', altKey: true }))).toBe('Alt+A');
  });

  // Ctrl becomes "Mod" on Windows and Linux; combos spelled "Ctrl+…" must
  // still be found (Ctrl+B = branch view).
  it('accepts both spellings of Ctrl off macOS', () => {
    // No DOM in this environment; handleKey checks the focused element.
    (globalThis as { HTMLElement?: unknown }).HTMLElement ??= class {};
    expect(commandForCombo('Ctrl+B')?.id).toBe('branchView');
    expect(handleKey(key({ key: 'b', code: 'KeyB', ctrlKey: true }))).toBe(true);
  });
});
