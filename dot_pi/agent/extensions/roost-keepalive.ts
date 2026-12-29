import { realpathSync } from "node:fs";
import { createRequire } from "node:module";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

// Keeps one warm connection to roost between turns, on the nearest Cloudflare edge it can get.
//
// The OpenAI SDK stops reading at `data: [DONE]` and cancels the body before the HTTP response has
// ended, so undici destroys the socket and every turn pays for a new TCP + TLS connection and a
// slow-start upload of the whole context. Here the rest of the body is read after a [DONE], which
// gives the socket back to the pool. Any other cancel (Esc, an error) still ends the request.
const ROOST_CHAT = "https://roost-api.cerulean.works/v1/chat/completions";
// undici's default is 4 s, shorter than many tool calls.
const KEEP_ALIVE_MS = 90_000;
const DRAIN_LIMIT_MS = 1_000;
// The route to Cloudflare is drawn anew for each TCP connection: about a third reach Kaohsiung
// (20 to 40 ms), the rest San Jose (160 ms). Of this many handshakes at once, the first to finish
// is kept and the others are closed.
const RACERS = 8;
// How long a request waits for the answer before it to give its connection back. Going ahead at
// once would open a second connection, and later turns would alternate between the two.
const HANDBACK_MS = 150;
const DONE = "data: [DONE]";
const INSTALLED = Symbol.for("roost-keepalive.installed");

const draining = new Set<Promise<void>>();

type Connected = (error: Error | null, socket: any) => void;

function racing(connect: (options: any, callback: Connected) => void) {
  return (options: any, callback: Connected) => {
    let settled = false;
    let failed = 0;
    for (let i = 0; i < RACERS; i++) {
      connect(options, (error, socket) => {
        if (settled) {
          socket?.on("error", () => {}).destroy();
        } else if (!error) {
          settled = true;
          callback(null, socket);
        } else if (++failed === RACERS) {
          settled = true;
          callback(error, null);
        }
      });
    }
  };
}

function keepAliveDispatcher(): unknown {
  // pi's proxy handling stays in charge where a proxy is set.
  const env = process.env;
  if (env.HTTPS_PROXY || env.https_proxy || env.HTTP_PROXY || env.http_proxy) return undefined;
  try {
    // The same undici as pi's fetch: a dispatcher of another version may not fit it.
    const undici = createRequire(realpathSync(process.argv[1]))("undici");
    const quiet = (dispatcher: any) => dispatcher.on("error", () => {});
    const client = (origin: unknown, options: object) => quiet(new undici.Client(origin, options));
    return quiet(
      new undici.Agent({
        allowH2: false,
        keepAliveTimeout: KEEP_ALIVE_MS,
        headersTimeout: 300_000,
        bodyTimeout: 300_000,
        connect: racing(
          undici.buildConnector({ allowH2: false, autoSelectFamilyAttemptTimeout: 2_000 }),
        ),
        factory: (origin: unknown, options: object) =>
          quiet(new undici.Pool(origin, { ...options, factory: client })),
      }),
    );
  } catch {
    return undefined;
  }
}

function drainAfterDone(response: Response): Response {
  if (!response.body || !response.headers.get("content-type")?.includes("text/event-stream")) {
    return response;
  }
  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  let tail = "";
  let done = false;
  const body = new ReadableStream<Uint8Array>(
    {
      async pull(controller) {
        const chunk = await reader.read();
        if (chunk.done) {
          controller.close();
          return;
        }
        tail = (tail + decoder.decode(chunk.value, { stream: true })).slice(-64);
        done = tail.trimEnd().endsWith(DONE);
        controller.enqueue(chunk.value);
      },
      async cancel(reason) {
        if (!done) return reader.cancel(reason);
        const timer = setTimeout(() => void reader.cancel(reason).catch(() => {}), DRAIN_LIMIT_MS);
        // Not awaited: the turn is over, and must not wait for the connection.
        const drain = (async () => {
          try {
            while (!(await reader.read()).done);
          } catch {
            // The connection broke; the next request makes another.
          } finally {
            clearTimeout(timer);
            draining.delete(drain);
          }
        })();
        draining.add(drain);
      },
    },
    { highWaterMark: 0 },
  );
  return new Response(body, {
    status: response.status,
    statusText: response.statusText,
    headers: response.headers,
  });
}

export default function (_pi: ExtensionAPI) {
  const shared = globalThis as any;
  if (shared[INSTALLED]) return; // /reload runs this again
  shared[INSTALLED] = true;
  const inner = globalThis.fetch;
  const dispatcher = keepAliveDispatcher();
  globalThis.fetch = (async (input: any, init?: any) => {
    const url = typeof input === "string" ? input : (input?.url ?? String(input));
    if (url !== ROOST_CHAT) return inner(input, init);
    if (draining.size > 0) {
      const limit = new Promise((resolve) => setTimeout(resolve, HANDBACK_MS));
      await Promise.race([Promise.all(draining), limit]);
    }
    return drainAfterDone(await inner(input, dispatcher ? { ...init, dispatcher } : init));
  }) as typeof fetch;
}
