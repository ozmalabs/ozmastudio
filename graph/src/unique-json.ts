/** Check decoded object names before JSON.parse collapses repeated members.
 * Callers retain their format-specific size limits. JSON.parse checks grammar. */
export function parseUniqueJson(text: string): unknown {
  if (typeof text !== 'string') throw new SyntaxError('Expected JSON text');
  const stack: (Set<string> | null)[] = [];
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (ch === '{' || ch === '[') {
      if (stack.length >= 64) throw new SyntaxError('JSON nesting exceeds 64 levels');
      stack.push(ch === '{' ? new Set<string>() : null);
    } else if (ch === '}' || ch === ']') {
      stack.pop();
    } else if (ch === '"') {
      const start = i;
      while (++i < text.length && text[i] !== '"') {
        if (text[i] === '\\') i++;
      }
      const names = stack.at(-1);
      if (!names) continue;
      let next = i + 1;
      while (next < text.length && /[ \t\r\n]/.test(text[next])) next++;
      if (text[next] !== ':') continue;
      const name: string = JSON.parse(text.slice(start, i + 1));
      if (names.has(name)) throw new SyntaxError('Duplicate JSON member');
      names.add(name);
    }
  }
  return JSON.parse(text);
}
