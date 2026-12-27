import type { Reply } from "./acts.ts";
import type { Answer, Changes, Commit, FieldSet, Head, Held, Me, Page, Refused, Version } from "./shapes.ts";

/** The server said no. */
export class Refusal extends Error {
  readonly status: number;
  readonly code: string;

  constructor(status: number, { code, message }: Refused) {
    super(message);
    this.status = status;
    this.code = code;
  }

  /** Whether asking again can help. */
  get isPassing(): boolean {
    return this.status >= 500 || this.status === 429;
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

  /** What changed after a commit. Without news, the server answers after `wait` seconds. */
  changed(since: Commit, wait: number, signal?: AbortSignal): Promise<Changes> {
    return this.#post<Changes>("/v1/team/changed", { since, limit: 200, wait }, signal);
  }

  me(): Promise<Me> {
    return this.#get<Me>("/v1/me");
  }

  async page(key: string): Promise<Version<Page>> {
    const at = this.#known;
    const value = await this.#get<Page>(`/api/page?${new URLSearchParams({ key })}`);
    return { id: key, version: value.version, at, value };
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
  act<Value>(path: string, body: unknown): Promise<Value> {
    return this.#post<Value>(path, body);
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
    return this.#send(path, { ...(signal && { signal }) });
  }

  #post<Value>(path: string, body: unknown, signal?: AbortSignal): Promise<Value> {
    const headers = { "Content-Type": "application/json" };
    return this.#send(path, { method: "POST", headers, body: JSON.stringify(body), ...(signal && { signal }) });
  }

  async #send<Value>(path: string, how: RequestInit): Promise<Value> {
    let answer: Response;
    try {
      answer = await this.#fetch(this.#space + path, { ...how, cache: "no-store" });
    } catch (why) {
      throw new Away("the server does not answer", { cause: why });
    }
    // It may break off in the middle, or something between us and the server may speak in its place.
    const said: unknown = await answer.json().catch(() => null);
    if (answer.ok && said !== null) return said as Value;
    if (answer.ok) throw new Away("the answer broke off");
    const { code = "unknown", message = `the server answered ${answer.status}` } = (said ?? {}) as Partial<Refused>;
    throw new Refusal(answer.status, { code, message });
  }
}
