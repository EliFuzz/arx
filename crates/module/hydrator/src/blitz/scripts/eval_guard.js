(() => {
  const NativeFunction = Function;
  const blocked = function () {
    throw new EvalError(
      "Refused to evaluate a string as JavaScript because 'unsafe-eval' is not an allowed source of script",
    );
  };
  blocked.prototype = NativeFunction.prototype;
  const replacement = { value: blocked, configurable: true, writable: true };
  const prototypes = [
    function () {},
    async function () {},
    function* () {},
    async function* () {},
  ].map(Object.getPrototypeOf);
  for (const prototype of prototypes)
    Object.defineProperty(prototype, "constructor", replacement);
  Object.defineProperty(globalThis, "eval", replacement);
  Object.defineProperty(globalThis, "Function", replacement);
})();
