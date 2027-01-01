import { baseName, dirName, extOf, stemOf } from './paths';

/** User-defined command shown in the context menu. */
export interface CustomCommand {
  id: string;
  name: string;
  command: string;
  info: string;
  silent: boolean;
}

/** Replaces %path%, %name%, %suffix%, %stem% and %parent% for one item. */
export function substituteCommand(template: string, path: string): string {
  const name = baseName(path);
  const suffix = extOf(name);
  const values: Record<string, string> = {
    path,
    name,
    suffix: suffix ? `.${suffix}` : '',
    stem: stemOf(name),
    parent: dirName(path),
  };
  return template.replace(/%(path|name|suffix|stem|parent)%/g, (_, key: string) => values[key]);
}
