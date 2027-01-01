// WHY: what the background page's scripts offer to the pages that ask for it
interface Window {
    acceptChange(file: string): Promise<unknown>;
    compareWith(answer: object, typed: string): Promise<string>;
    keepFolder(entry: object): void;
    modeNow(): Promise<string>;
    unkeptNow(): any[];
}

// WHY: every id the scripts ask for is written in the page beside them
interface Document {
    getElementById(elementId: string): HTMLInputElement;
}

// WHY: the WebAssembly glue is built from crates/hash-gordon-web, and is not in the repository
declare function wasm_bindgen(options: { module_or_path: string }): Promise<unknown>;

declare namespace wasm_bindgen {
    class Check {
        update(piece: Uint8Array): void;
        finish(name: string): void;
        ask(url: string): string;
        answered(number: number, body: string): void;
        absent(number: number): void;
        unanswered(number: number, why: string): void;
        listed(label: string, bytes: Uint8Array): void;
        judge(history: string): string;
    }
    function forgotten(history: string, name: string): string;
    function describes(candidate: string, name: string): boolean;
}
