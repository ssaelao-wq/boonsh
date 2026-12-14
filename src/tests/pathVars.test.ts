import { describe, expect, it } from 'vitest';
import { cdLine } from '../pathVars';

describe('cdLine', () => {
  it('keeps the plain form for ordinary names', () => {
    expect(cdLine("E:\\Kid's films")).toBe('cd "E:\\Kid\'s films"\r');
  });
  it('uses -LiteralPath for names PowerShell would read as something else', () => {
    expect(cdLine('E:\\Movie [1080p]')).toBe("cd -LiteralPath 'E:\\Movie [1080p]'\r");
    expect(cdLine("E:\\Kid's $5 ’x’")).toBe("cd -LiteralPath 'E:\\Kid''s $5 ’’x’’'\r");
  });
});
