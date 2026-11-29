// What the tests read of Node (they run in it; the portal does not): a file's text. Declared here rather than adding
// Node's type definitions to a browser program's build.
declare module 'node:fs' {
  export function readFileSync(path: URL, encoding: 'utf8'): string;
}
