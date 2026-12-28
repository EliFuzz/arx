(() => {
  const ipc = globalThis.ipc;
  const pending = new Map();
  let nextRequestId = 0;
  const { encodeBase64, binaryBody, namedError, entriesOf } =
    globalThis.__cfCodec;
  const { Response } = globalThis;

  const defaultContentType = (body) =>
    typeof body === "string"
      ? "text/plain;charset=UTF-8"
      : "application/x-www-form-urlencoded;charset=UTF-8";

  const release = (id) => {
    const entry = pending.get(id);
    if (!entry) {
      return null;
    }
    pending.delete(id);
    globalThis.__cfInflight -= 1;
    clearTimeout(entry.timer);
    return entry;
  };

  globalThis.__cfHttpSettle = (id, response) => {
    const entry = release(id);
    if (!entry) {
      return;
    }
    if (response) {
      entry.resolve(response);
    } else {
      entry.reject(new TypeError("Failed to fetch"));
    }
  };

  const buildRequest = (url, options) => {
    const method = String(options.method ?? "GET").toUpperCase();
    const hasBody =
      options.body != null && method !== "GET" && method !== "HEAD";
    const bytes = hasBody ? binaryBody(options.body) : null;
    const headers = [...entriesOf(options.headers)];
    const hasContentType = headers.some(
      ([name]) => String(name).toLowerCase() === "content-type",
    );
    if (hasBody && !bytes && !hasContentType) {
      headers.push(["content-type", defaultContentType(options.body)]);
    }
    return {
      url: new URL(String(url), location.href).href,
      method,
      headers,
      body: bytes ? encodeBase64(bytes) : hasBody ? String(options.body) : null,
      binaryBody: bytes !== null,
      options: {
        credentials: options.credentials,
        mode: options.mode,
        redirect: options.redirect,
        cache: options.cache,
        referrer: options.referrer,
      },
    };
  };

  globalThis.__cfBuildRequest = buildRequest;

  globalThis.__cfHttpFetch = (url, options = {}) =>
    new Promise((resolve, reject) => {
      const { signal, timeout } = options;
      const id = nextRequestId++;
      const abandon = (name, message) => {
        if (release(id)) {
          ipc.postMessage(JSON.stringify({ cancel: id }));
          reject(namedError(name, message));
        }
      };
      if (signal?.aborted) {
        return reject(namedError("AbortError", "The user aborted a request."));
      }
      const request = buildRequest(url, options);
      const entry = { resolve, reject };
      pending.set(id, entry);
      globalThis.__cfInflight += 1;
      signal?.addEventListener("abort", () =>
        abandon("AbortError", "The user aborted a request."),
      );
      if (timeout > 0) {
        entry.timer = setTimeout(
          () => abandon("TimeoutError", "The operation timed out."),
          timeout,
        );
      }
      ipc.postMessage(JSON.stringify({ id, ...request }));
    });

  globalThis.__cfHttpFetchSync = (url, options = {}) =>
    JSON.parse(
      __cfHttpSendSync(
        JSON.stringify({ id: 0, ...buildRequest(url, options) }),
      ),
    );

  globalThis.fetch = (input, init = {}) =>
    globalThis
      .__cfHttpFetch(input?.url ?? input, {
        method: init.method ?? input?.method,
        headers: init.headers ?? input?.headers,
        body: init.body ?? input?.body,
        signal: init.signal ?? input?.signal,
        credentials: init.credentials ?? input?.credentials,
        mode: init.mode ?? input?.mode,
        redirect: init.redirect ?? input?.redirect,
        cache: init.cache ?? input?.cache,
        referrer: init.referrer ?? input?.referrer,
      })
      .then(({ body, ...rest }) => new Response(body, rest));
})();
