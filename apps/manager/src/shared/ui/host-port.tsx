/** An address whose port is always in sight: a long host is shortened before it. */
export function HostPort({ host, port }: { host: string; port: number }) {
  return (
    <span className="flex min-w-0">
      <span className="truncate">{host}</span>
      <span className="shrink-0">:{port}</span>
    </span>
  );
}
