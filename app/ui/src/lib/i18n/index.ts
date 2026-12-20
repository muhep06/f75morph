import { en, type Messages } from './en';
import { tr } from './tr';

export type { Messages };

export function pickMessages(language: string): Messages {
  return language.toLowerCase().startsWith('tr') ? tr : en;
}

export function format(template: string, values: Record<string, string>): string {
  return template.replace(/\{(\w+)\}/g, (match, key: string) => values[key] ?? match);
}
