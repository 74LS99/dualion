import { describe, expect, it } from 'vitest';
import { substituteCommand } from './customCommands';

describe('customCommands', () => {
  it('substitutes pathlib-style placeholders', () => {
    expect(substituteCommand('echo %path% | %name% | %suffix% | %stem% | %parent%', '/home/user/my file.tar.gz')).toBe(
      'echo /home/user/my file.tar.gz | my file.tar.gz | .gz | my file.tar | /home/user',
    );
  });

  it('replaces repeated placeholders and handles missing suffixes', () => {
    expect(substituteCommand('%path% %path% %suffix% %stem%', '/tmp/README')).toBe('/tmp/README /tmp/README  README');
  });
});
