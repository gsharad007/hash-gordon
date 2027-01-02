// WHY: Firefox gives a listener the response headers only when it asks for them
function seenBy(details, extra) {
    const copy = { ...details };
    if (!extra.includes("responseHeaders")) {
        delete copy.responseHeaders;
    }
    return copy;
}

export function emitter() {
    const listeners = [];
    const addListener = (listener, filter, extra = []) =>
        listeners.push({ listener, filter, extra });
    const fire = (details) =>
        listeners
            .filter(({ filter }) => !filter?.types || filter.types.includes(details.type))
            .map(({ listener, extra }) => listener(seenBy(details, extra)));
    return { addListener, fire };
}

export function local(stored) {
    return {
        get: async (name) => (name in stored ? { [name]: structuredClone(stored[name]) } : {}),
        set: async (values) => Object.assign(stored, structuredClone(values)),
        remove: async (names) => names.forEach((name) => delete stored[name]),
    };
}

function filterOf(filters) {
    const filter = { written: [], close() {} };
    filter.write = (data) => filter.written.push(data);
    filters.push(filter);
    return filter;
}

function webRequest(seen) {
    return {
        onBeforeRequest: emitter(),
        onHeadersReceived: emitter(),
        onErrorOccurred: emitter(),
        filterResponseData: () => filterOf(seen.filters),
    };
}

function downloads(seen) {
    return {
        onChanged: emitter(),
        download: async () => 100,
        cancel: async () => {},
        erase: async () => {},
        search: async ({ id }) => [seen.items.get(id)],
    };
}

// WHY: an app from before pasting gives the hash it found, and no word on the one pasted
function answerOf(helper) {
    const sha256 = helper === "old" ? "a".repeat(64) : "";
    return { word: "UNVERIFIED", reason: "asked", sha256, sources: [], alarm: false };
}

async function native(helper, message) {
    if (helper === "silent" && message.type === "verify") {
        return new Promise(() => {});
    }
    if (!helper) {
        throw new Error("No such native application");
    }
    return message.type === "status" ? {} : { ...answerOf(helper), file: message.file };
}

function runtime(seen, helper) {
    return {
        onConnect: emitter(),
        getURL: (name) => name,
        sendNativeMessage: (host, message) => {
            seen.sent.push(message);
            return native(helper, message);
        },
    };
}

function buttonOf(seen) {
    const setIcon = async ({ path }) => seen.icons.push(path);
    return { setBadgeBackgroundColor: async () => {}, setBadgeText: async () => {}, setIcon };
}

function noticesOf(seen) {
    const create = async (note) => seen.notified.push(note);
    const tabs = { create: async (tab) => seen.opened.push(tab) };
    return { notifications: { create, onClicked: emitter() }, tabs };
}

export function browserOf(seen, helper) {
    return {
        storage: { local: local(seen.stored), onChanged: emitter() },
        webRequest: webRequest(seen),
        downloads: downloads(seen),
        runtime: runtime(seen, helper),
        ...noticesOf(seen),
        browserAction: buttonOf(seen),
    };
}

class FakeCheck {
    constructor(asked, failing) {
        Object.assign(this, { seen: asked, failing });
    }

    update() {
        if (this.failing) {
            throw new Error("trapped");
        }
    }

    finish(name) {
        this.name = name;
    }

    ask() {
        return JSON.stringify(["https://example.org/a.zip.sha256"]);
    }

    unanswered(number, why) {
        this.seen.unanswered.push(why);
    }

    answered() {}

    absent() {}

    listed() {}

    judge(history) {
        if (history.startsWith("damaged")) {
            // WHY: the library throws its message itself, not an Error that carries it
            throw "line 1 of the history is damaged";
        }
        const answer = { file: this.name, word: "UNVERIFIED", reason: "", sha256: "a".repeat(64) };
        const known = history.includes(`\t${this.name}\n`);
        const kept = known ? history : `${history}new\t${this.name}\n`;
        return JSON.stringify({ answer: { ...answer, sources: [], alarm: false }, history: kept });
    }
}

function forgotten(history, name) {
    return history.replace(new RegExp(`^.*\\t${name}\\n`, "m"), "");
}

const loaded = async () => {};

export function engineOf(seen, failing) {
    const Check = class extends FakeCheck {
        constructor() {
            super(seen.asked, failing);
        }
    };
    const describes = (candidate) => candidate === "checksums";
    return Object.assign(loaded.bind(null), { Check, describes, forgotten });
}
