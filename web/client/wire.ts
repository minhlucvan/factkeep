import type { Reply } from "./acts.ts";
import type { Answer, Commit, FieldRefused, FieldSet, FileOpened, FrameOnAnswer, FrameReadAnswer, Head, Held, Me, NewsEvent, NewsTold, Page, Refused, Version } from "./shapes.ts";

/** The server said no. */
export class Refusal extends Error {
  readonly status: number;
  readonly code: string;
  /** What stands there now, if someone else was faster with a value. */
  readonly now: Held | undefined;
  /** What fits, for each value that does not. */
  readonly fits: readonly string[];

  constructor(status: number, { code, message, now, values = [] }: Refused & Partial<FieldRefused> & { values?: { fits: string }[] }) {
    // What fits is said for people. The message of the server names the address of the page too, for programs.
    super(values.length ? values.map(({ fits }) => `${fits}.`).join(" ") : message);
    this.status = status;
    this.code = code;
    this.now = now;
    this.fits = values.map(({ fits }) => fits);
  }

  /** Whether asking again can help. */
  get isPassing(): boolean {
    return this.status >= 500 || this.status === 429;
  }

  /** Whether this server is older than the app and does not know what was asked. What needs it is then not there. */
  get isUnknown(): boolean {
    return this.status === 404 && /^there is no (such route|action )/.test(this.message);
  }
}

/** No answer came. */
export class Away extends Error {}

export type SetField = { name: string; was: Held; now: Held };

/** The only place that speaks to the server. It speaks to `/api` and `/v1` as they are today.
 *
 * Their answers do not say at which commit they stand. So each gets the newest commit that was known before it was
 * asked: it stands there or later, and never earlier. */
export class Wire {
  #known: Commit = 0;
  #space: string;
  readonly #fetch: typeof fetch;

  /** `space` is what stands before each address, such as `/s/tea`. */
  constructor(space: string, ask: typeof fetch = (...given) => fetch(...given)) {
    this.#space = space;
    this.#fetch = ask;
  }

  /** From now on each question names this space. Without a name the server does not know which one is meant, as soon as
   * this browser is signed in to a second one. */
  stay(space: string): void {
    this.#space = space;
  }

  /** The space stands at this commit, or later. */
  heard(at: Commit): void {
    this.#known = Math.max(this.#known, at);
  }

  forget(): void {
    this.#known = 0;
  }

  /** Where the space stands now. */
  async head(signal?: AbortSignal): Promise<Commit> {
    const { upto } = await this.#get<Head>(`/api/activity?since=${Number.MAX_SAFE_INTEGER}`, signal);
    return upto;
  }

  /** What changed in all spaces of this browser. Without news, the server answers after `wait` seconds. */
  askNews(from: string | undefined, wait: number, signal: AbortSignal): Promise<NewsTold> {
    return this.#read(this.#send("/v1/ask/news", posted({ ...(from !== undefined && { from }), wait }, signal)));
  }

  /** Keeps the line for news open, and tells what comes. The browser has a part for that, but it cannot go on where
   * another tab stopped, and does not say why the server refused.
   *
   * `mark` is how far all has been told. The events of one message have the same mark, and the line can break between two
   * of them. So a mark counts when the next message comes. A beat is a message of its own. */
  async open(from: string | undefined, tell: (event: NewsEvent, mark: string | undefined) => void, signal: AbortSignal): Promise<number | undefined> {
    const answer = await this.#send("/v1/news", { signal, headers: from === undefined ? {} : { "Last-Event-ID": from } });
    const body = answer.body?.getReader();
    const letters = new TextDecoder();
    let [rest, mark, last, wait] = ["", from, from, undefined as number | undefined];
    for (;;) {
      const part = await body?.read().catch((why: unknown) => {
        throw new Away("the line broke off", { cause: why });
      });
      if (!part || part.done) return wait;
      const blocks = (rest + letters.decode(part.value, { stream: true })).split("\n\n");
      rest = blocks.pop() ?? "";
      for (const block of blocks) {
        const said = new Map(block.split("\n").map((line) => [line.slice(0, line.indexOf(": ")), line.slice(line.indexOf(": ") + 2)]));
        if (said.has("retry")) wait = Number(said.get("retry"));
        const [id, data] = [said.get("id"), said.get("data")];
        if (data === undefined) continue;
        const event = JSON.parse(data) as NewsEvent;
        if (id !== undefined && id !== last) [mark, last] = [last, id];
        if (event.event === "beat") mark = last;
        tell(event, mark);
      }
    }
  }

  me(): Promise<Me> {
    return this.#get<Me>("/v1/me");
  }

  async page(key: string, version?: number): Promise<Version<Page>> {
    const at = this.#known;
    const value = await this.#get<Page>(`/api/page?${new URLSearchParams({ key, ...(version && { version: String(version) }) })}`);
    return { id: key, version: value.version, at, value };
  }

  /** One file of a page that is a folder, for the editor. */
  opened(key: string, path: string): Promise<FileOpened> {
    return this.#get<FileOpened>(`/v1/page/file/edit?${new URLSearchParams({ key, path })}`);
  }

  /** A question that is written as its address, and behind a space what is sent with it, if something is. */
  async ask(question: string): Promise<Answer<unknown>> {
    const at = this.#known;
    const end = question.indexOf(" ");
    const value =
      end < 0
        ? await this.#get<unknown>(question)
        : await this.#post<unknown>(question.slice(0, end), JSON.parse(question.slice(end + 1)));
    return { at, value };
  }

  /** Does something that is no commit, such as giving a right. */
  /** `isLeaving`: the page closes now, and the browser still has to send it. */
  act<Value>(path: string, body: unknown, isLeaving = false): Promise<Value> {
    return this.#read(this.#send(this.#space + path, { ...posted(body), ...(isLeaving && { keepalive: true }) }));
  }

  /** Keeps a file by the SHA-256 of its bytes. No page has it yet. */
  keepFile(sha256: string, bytes: Blob, signal: AbortSignal): Promise<{ new: boolean }> {
    return this.#read(this.#send(`${this.#space}/v1/files/${sha256}`, { method: "PUT", body: bytes, signal }));
  }

  /** What is stored, as the bytes that it is. */
  async file(path: string): Promise<Blob> {
    return (await this.#send(this.#space + path, {})).blob();
  }

  /** A built part of the app, for a closed frame that can ask for nothing itself. */
  async part(address: string): Promise<Blob> {
    return (await this.#send(address, {})).blob();
  }

  /** One named read of a frame's view. The ticket is the only secret, and no login is sent. */
  frameRead(ticket: string, name: string): Promise<FrameReadAnswer> {
    return this.#read(this.#send(`/frame/${encodeURIComponent(ticket)}/bridge/read?${new URLSearchParams({ name })}`, {}));
  }

  /** Whether the rows of a named read changed since `token`. The ticket is the only secret. */
  frameOn(ticket: string, name: string, token?: string): Promise<FrameOnAnswer> {
    return this.#read(this.#send(`/frame/${encodeURIComponent(ticket)}/bridge/on?${new URLSearchParams({ name, ...(token !== undefined && { token }) })}`, {}));
  }

  /** Sent twice, it is done once: the server sees that the new value stands there already. */
  setField(key: string, { name, was, now }: SetField): Promise<Reply> {
    return this.#act(key, () => this.#post<FieldSet>("/api/page/field", { key, name, was, now }));
  }

  async #act(key: string, send: () => Promise<{ version: number }>): Promise<Reply> {
    try {
      const { version } = await send();
      // Whatever is asked from now on has this change.
      const at = await this.head();
      this.heard(at);
      return { kind: "done", version, at };
    } catch (error) {
      if (!(error instanceof Refusal) || error.isPassing) throw error;
      if (error.code !== "both") return { kind: "refused", why: error.message };
      const { version, at } = await this.page(key);
      return { kind: "clash", version, at };
    }
  }

  #get<Value>(path: string, signal?: AbortSignal): Promise<Value> {
    return this.#read(this.#send(this.#space + path, { ...(signal && { signal }) }));
  }

  #post<Value>(path: string, body: unknown): Promise<Value> {
    return this.#read(this.#send(this.#space + path, posted(body)));
  }

  async #read<Value>(sent: Promise<Response>): Promise<Value> {
    // It may break off in the middle.
    const said: unknown = await (await sent).json().catch(() => null);
    if (said === null) throw new Away("the answer broke off");
    return said as Value;
  }

  /** Gives only an answer that is no refusal. */
  async #send(path: string, how: RequestInit): Promise<Response> {
    let answer: Response;
    try {
      answer = await this.#fetch(path, { ...how, cache: "no-store" });
    } catch (why) {
      throw new Away("the server does not answer", { cause: why });
    }
    if (answer.ok) return answer;
    // Something between us and the server may speak in its place.
    const said: unknown = await answer.json().catch(() => null);
    const { code = "unknown", message = `the server answered ${answer.status}`, ...more } = (said ?? {}) as Partial<FieldRefused>;
    throw new Refusal(answer.status, { ...more, code, message });
  }
}

const posted = (body: unknown, signal?: AbortSignal): RequestInit => ({
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify(body),
  ...(signal && { signal }),
});
