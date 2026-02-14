/**
 * JetCrab Prelude (ES2025 Polyfills)
 * Injected at startup to bring the engine to the bleeding edge.
 */

(function () {
    // console.log("[JetCrab] Loading ES2025 Polyfills...");

    // ES2025 Set methods (union, intersection, etc.) if missing
    if (!Set.prototype.union) {
        Set.prototype.union = function (other) {
            const result = new Set(this);
            for (const item of other) {
                result.add(item);
            }
            return result;
        };
    }

    if (!Set.prototype.intersection) {
        Set.prototype.intersection = function (other) {
            const result = new Set();
            for (const item of other) {
                if (this.has(item)) {
                    result.add(item);
                }
            }
            return result;
        };
    }

    if (!Set.prototype.difference) {
        Set.prototype.difference = function (other) {
            const result = new Set(this);
            for (const item of other) {
                result.delete(item);
            }
            return result;
        };
    }

    // Iterator Helpers (simple mocks)
    if (!Iterator.prototype.map) {
        // This is complex to polyfill correctly without full Iterator protocol support in engine,
        // but we can add stubs or simple implementations if the engine supports generators.
    }

    // console.log("[JetCrab] ES2025 Polyfills Loaded.");
})();
