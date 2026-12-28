function installTrustedTypes({ names, wildcard, duplicates }) {
  const secret = Symbol();
  const values = new WeakMap();
  const createdNames = new Set();
  let defaultRules = null;
  const defineType = (name) =>
    ({
      [name]: class {
        constructor(token, value) {
          if (token !== secret) throw new TypeError("Illegal constructor");
          values.set(this, value);
        }
        toString() {
          return values.get(this);
        }
        toJSON() {
          return values.get(this);
        }
      },
    })[name];
  const TrustedHTML = defineType("TrustedHTML");
  const TrustedScript = defineType("TrustedScript");
  const TrustedScriptURL = defineType("TrustedScriptURL");
  const kinds = {
    createHTML: TrustedHTML,
    createScript: TrustedScript,
    createScriptURL: TrustedScriptURL,
  };

  const createPolicy = (name, rules = {}) => {
    if (
      !(wildcard || names.includes(name)) ||
      (!duplicates && createdNames.has(name))
    ) {
      throw new TypeError(`Policy "${name}" disallowed.`);
    }
    createdNames.add(name);
    if (name === "default") defaultRules = rules;
    const policy = { name };
    for (const [method, Type] of Object.entries(kinds)) {
      policy[method] = (input, ...args) => {
        if (typeof rules[method] !== "function")
          throw new TypeError(`Policy "${name}" lacks ${method}.`);
        return new Type(secret, String(rules[method](String(input), ...args)));
      };
    }
    return Object.freeze(policy);
  };

  const coerce = (input, method, Type, sink) => {
    if (input instanceof Type) return String(input);
    const converted = defaultRules?.[method]?.(String(input), sink);
    if (converted != null) return String(converted);
    throw new TypeError(`This document requires '${Type.name}' assignment.`);
  };
  const always = () => true;
  const isScript = (node) => node.localName === "script";
  const guardSetter = (
    prototype,
    property,
    method,
    Type,
    sink,
    applies = always,
  ) => {
    const descriptor = Object.getOwnPropertyDescriptor(prototype, property);
    Object.defineProperty(prototype, property, {
      ...descriptor,
      set(value) {
        descriptor.set.call(
          this,
          applies(this) ? coerce(value, method, Type, sink) : value,
        );
      },
    });
  };
  const guardMethod = (
    target,
    name,
    index,
    method,
    Type,
    sink,
    applies = always,
  ) => {
    const native = target[name];
    target[name] = function (...args) {
      if (applies(this, args))
        args[index] = coerce(args[index], method, Type, sink);
      return native.apply(this, args);
    };
  };
  const NativeFunction = Function;
  const guardedFunction = function (...args) {
    if (!args.length) args.push("");
    args[args.length - 1] = coerce(
      args[args.length - 1],
      "createScript",
      TrustedScript,
      "Function",
    );
    return Reflect.construct(NativeFunction, args);
  };
  guardedFunction.prototype = NativeFunction.prototype;
  const functionConstructor = {
    value: guardedFunction,
    configurable: true,
    writable: true,
  };
  const functionPrototypes = [
    function () {},
    async function () {},
    function* () {},
    async function* () {},
  ];
  for (const member of functionPrototypes) {
    Object.defineProperty(
      Object.getPrototypeOf(member),
      "constructor",
      functionConstructor,
    );
  }
  Object.defineProperty(globalThis, "Function", functionConstructor);

  for (const property of ["innerHTML", "outerHTML"])
    guardSetter(
      Element.prototype,
      property,
      "createHTML",
      TrustedHTML,
      `Element ${property}`,
    );
  guardMethod(
    Element.prototype,
    "insertAdjacentHTML",
    1,
    "createHTML",
    TrustedHTML,
    "Element insertAdjacentHTML",
  );
  for (const name of ["write", "writeln"])
    guardMethod(
      document,
      name,
      0,
      "createHTML",
      TrustedHTML,
      `Document ${name}`,
    );
  for (const [prototype, property] of [
    [Node.prototype, "textContent"],
    [HTMLElement.prototype, "innerText"],
  ])
    guardSetter(
      prototype,
      property,
      "createScript",
      TrustedScript,
      `HTMLScriptElement ${property}`,
      isScript,
    );
  guardSetter(
    Element.prototype,
    "src",
    "createScriptURL",
    TrustedScriptURL,
    "HTMLScriptElement src",
    isScript,
  );
  guardMethod(
    Element.prototype,
    "setAttribute",
    1,
    "createScriptURL",
    TrustedScriptURL,
    "HTMLScriptElement src",
    (element, [name]) =>
      isScript(element) && String(name).toLowerCase() === "src",
  );

  Object.assign(globalThis, { TrustedHTML, TrustedScript, TrustedScriptURL });
  globalThis.trustedTypes = Object.freeze({
    createPolicy,
    isHTML: (value) => value instanceof TrustedHTML,
    isScript: (value) => value instanceof TrustedScript,
    isScriptURL: (value) => value instanceof TrustedScriptURL,
  });
}
