import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { subscribe } from "@/shared/api/events";
import { liveApi, type DialogAnswer, type Page, type PageDialog } from "@/shared/api/live";
import { Button } from "@/shared/ui/button";
import { Input } from "@/shared/ui/input";

/** A dialog that waits; `serial` tells it from the next one of the same page. */
type Waiting = PageDialog & { serial: number };

/** The dialogs that wait for an answer, the last one of each page. */
function useDialogs(pages: Page[]): [Waiting[], (dialog: Waiting) => void] {
  const [dialogs, setDialogs] = React.useState<Waiting[]>([]);
  const next = React.useRef(1);
  React.useEffect(
    () => subscribe(() => liveApi.dialogOpened((dialog) => {
      const waiting = { ...dialog, serial: next.current++ };
      setDialogs((list) => [...list.filter((other) => other.page !== dialog.page), waiting]);
    })),
    [],
  );
  const forget = React.useCallback((dialog: Waiting) => setDialogs((list) => list.filter((other) => other !== dialog)), []);
  return [dialogs.filter((dialog) => pages.some((page) => page.id === dialog.page)), forget];
}

/** The two answers a dialog offers, as Chrome words them; an alert has one. `careful`: the second is the one to take. */
const ANSWERS: Record<PageDialog["kind"], { yes: string; no?: string; careful?: boolean }> = {
  alert: { yes: "live.ok" },
  confirm: { yes: "live.ok", no: "confirm.cancel" },
  prompt: { yes: "live.ok", no: "confirm.cancel" },
  beforeunload: { yes: "live.leave", no: "live.stay" },
  login: { yes: "live.sign_in", no: "confirm.cancel" },
  permission: { yes: "live.allow", no: "live.block" },
  insecure_site: { yes: "live.go_on", no: "live.go_back", careful: true },
};

/** Who asks, unless the message names the site itself. */
export function asker({ origin, message }: Pick<PageDialog, "origin" | "message">): string | undefined {
  const host = origin?.split("://").pop();
  return host && message.includes(host) ? undefined : origin;
}

function DialogForm({ dialog, answer }: { dialog: PageDialog; answer: (answer: DialogAnswer) => void }) {
  const { t } = useI18n();
  const words = ANSWERS[dialog.kind];
  const from = asker(dialog);
  const [text, setText] = React.useState(dialog.default_text ?? "");
  const [username, setUsername] = React.useState("");
  const [password, setPassword] = React.useState("");
  const accept = (event: React.FormEvent) => {
    event.preventDefault();
    if (dialog.kind === "prompt") answer({ accept: true, text });
    else if (dialog.kind === "login") answer({ accept: true, username, password });
    else answer({ accept: true });
  };
  const refuse = words.no && (
    <Button type="button" variant={words.careful ? "primary" : "ghost"} size="sm" onClick={() => answer({ accept: false })}>{t(words.no)}</Button>
  );
  return (
    <form data-testid="live-dialog" onSubmit={accept}
      className="flex shrink-0 flex-wrap items-center gap-2 border-b border-line bg-surface-2 px-3 py-2 text-[13px]">
      <div className="max-h-24 min-w-40 flex-1 overflow-auto break-words whitespace-pre-line">
        {from && <span className="mr-1.5 text-text-2">{from}</span>}
        {dialog.message || t("live.leave_page")}
      </div>
      {dialog.kind === "prompt" && <Input autoFocus value={text} className="h-8 w-56" onChange={(event) => setText(event.target.value)} />}
      {dialog.kind === "login" && (
        <>
          <Input autoFocus value={username} placeholder={t("live.username")} autoComplete="off" className="h-8 w-40" onChange={(event) => setUsername(event.target.value)} />
          <Input type="password" value={password} placeholder={t("live.password")} autoComplete="off" className="h-8 w-40" onChange={(event) => setPassword(event.target.value)} />
        </>
      )}
      {!words.careful && refuse}
      <Button type="submit" size="sm" variant={words.careful ? "ghost" : "primary"}>{t(words.yes)}</Button>
      {words.careful && refuse}
    </form>
  );
}

/** What the active page's dialog asks, above the page: Chrome's own dialog has no place in the frames. */
export function PageDialogBar({ id, pages, active }: { id: string; pages: Page[]; active?: Page }) {
  const [dialogs, forget] = useDialogs(pages);
  const dialog = dialogs.find((waiting) => waiting.page === active?.id);
  if (!dialog) return null;
  const answer = (given: DialogAnswer) => {
    forget(dialog);
    // Answered elsewhere, or gone with its page: nothing waits any more.
    liveApi.answerDialog(id, dialog.page, given).catch(() => undefined);
  };
  return <DialogForm key={dialog.serial} dialog={dialog} answer={answer} />;
}
