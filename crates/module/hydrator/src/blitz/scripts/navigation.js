(() => {
  let currentHref = location.href;
  let applyingHistoryUrl = false;

  const capture = (url, { method, body, headers } = {}) => {
    globalThis.__cfNavigation ??= { url, method, body, headers };
  };

  const formFields = (form) => {
    const fields = new URLSearchParams();
    for (const field of form.querySelectorAll("[name]")) {
      fields.append(
        field.getAttribute("name"),
        field.value ?? field.getAttribute("value") ?? "",
      );
    }
    return fields;
  };

  const submitForm = function () {
    const action = this.getAttribute("action") || location.href;
    const method = (this.getAttribute("method") || "get").toUpperCase();
    if (method === "GET") {
      return capture(action);
    }
    const { url, ...request } = __cfBuildRequest(action, {
      method,
      body: formFields(this),
    });
    capture(url, request);
  };
  Object.getPrototypeOf(document.createElement("form")).submit = submitForm;

  location.assign = (url) => capture(url);
  location.replace = (url) => capture(url);
  try {
    Object.defineProperty(location, "href", {
      configurable: true,
      get: () => currentHref,
      set: (url) => {
        if (applyingHistoryUrl) {
          currentHref = String(url);
          return;
        }
        capture(url);
      },
    });
    Object.defineProperty(location, "origin", {
      configurable: true,
      get: () => new URL(currentHref).origin,
    });
  } catch (_) {}

  if (typeof history === "object" && history !== null) {
    const stopApplyingHistoryUrl = () => {
      applyingHistoryUrl = false;
    };
    window.addEventListener("popstate", stopApplyingHistoryUrl);
    for (const name of ["pushState", "replaceState", "go"]) {
      const native = history[name];
      history[name] = function (...args) {
        applyingHistoryUrl = true;
        try {
          return native.apply(this, args);
        } finally {
          if (name === "go") setTimeout(stopApplyingHistoryUrl, 0);
          else stopApplyingHistoryUrl();
        }
      };
    }
  }
})();
