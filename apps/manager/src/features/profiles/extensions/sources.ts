/** What can be added as an extension among the paths dropped onto the window. */

/** Files that belong to other parts of the window. */
const OTHERS = /\.(lbprofile|json|txt)$/i;

/** The extensions among dropped paths: folders, `.crx` and `.zip` files (whether a folder is one, the service says). */
export function extensionPaths(paths: string[]): string[] {
  return paths.filter((path) => !OTHERS.test(path));
}

/** The last part of a path, for a message. */
export function fileName(path: string): string {
  return path.replace(/[\\/]+$/, "").split(/[\\/]/).pop() ?? path;
}
