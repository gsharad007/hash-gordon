"use strict";

// WHY: the setup page holds the permission to the folder, so it lasts only as long as that tab
const folder = {};
folder.entry = null;
folder.holder = null;

const LARGEST_LIST = 1 << 20;
const MOST_ENTRIES = 100000;

browser.runtime.onConnect.addListener((port) => {
    folder.holder = port;
    port.onDisconnect.addListener(() => {
        if (folder.holder === port) {
            folder.entry = null;
        }
    });
});

function fileAt(root, path) {
    return new Promise((found, missing) => {
        root.getFile(path, {}, (entry) => entry.file(found, missing), missing);
    });
}

function directoryAt(root, path) {
    return new Promise((found, missing) =>
        path ? root.getDirectory(path, {}, found, missing) : found(root),
    );
}

// WHY: a list could be among what is left out, so a folder too full is an error, not a shorter look
function gather(all, some) {
    if (all.length + some.length > MOST_ENTRIES) {
        throw new Error("the folder holds too much to look through for checksum lists");
    }
    for (const one of some) {
        all.push(one);
    }
}

async function entriesOf(root, path) {
    const reader = (await directoryAt(root, path)).createReader();
    const batch = () => new Promise((read, failed) => reader.readEntries(read, failed));
    const all = [];
    for (let some = await batch(); some.length > 0; some = await batch()) {
        gather(all, some);
    }
    return all;
}

function below(filename, root) {
    const parts = filename.split(/[\\/]/);
    return parts
        .map((part, at) => (part === root ? parts.slice(at + 1).join("/") : ""))
        .filter(Boolean)
        .reverse();
}

// WHY: only the path below the folder's name is known, so the size tells another file apart
async function sized(path, size) {
    try {
        const blob = await fileAt(folder.entry, path);
        return size < 0 || blob.size === size ? { path, blob } : null;
    } catch {
        // WHY: not there under this path, and the other paths it could be under are tried
        return null;
    }
}

async function located({ filename, fileSize }) {
    for (const path of below(filename, folder.entry.name)) {
        const found = await sized(path, fileSize);
        if (found) {
            return found;
        }
    }
    return null;
}

async function addList(check, path) {
    const blob = await fileAt(folder.entry, path);
    if (blob.size <= LARGEST_LIST) {
        check.listed(baseName(path), new Uint8Array(await blob.arrayBuffer()));
    }
}

async function addLists(check, path) {
    const name = baseName(path);
    const inside = path.slice(0, -name.length).replace(/\/$/, "");
    const near = await entriesOf(folder.entry, inside);
    const lists = near.filter((one) => one.isFile && wasm_bindgen.describes(one.name, name));
    for (const entry of lists) {
        await addList(check, inside ? `${inside}/${entry.name}` : entry.name);
    }
}

async function checkFromFolder(item) {
    const found = await located(item);
    if (!found) {
        return unchecked(item.filename, "not checked: it is not in the folder you dropped");
    }
    const check = await hashed(found.blob, item.filename);
    await addLists(check, found.path);
    return judged(check, item);
}
