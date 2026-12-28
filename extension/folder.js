"use strict";

// WHY: the setup page holds the permission to the folder, so it lasts only as long as that tab
const folder = { entry: null };

const LARGEST_LIST = 1 << 20;

browser.runtime.onConnect.addListener((port) => {
    port.onDisconnect.addListener(() => {
        folder.entry = null;
    });
});

function fileAt(root, path) {
    return new Promise((found, missing) => {
        root.getFile(path, {}, (entry) => entry.file(found, missing), missing);
    });
}

function entriesOf(root, path) {
    return new Promise((done, failed) => {
        const read = (directory) => {
            const reader = directory.createReader();
            const all = [];
            const next = () => {
                reader.readEntries((some) => {
                    all.push(...some);
                    return some.length ? next() : done(all);
                }, failed);
            };
            next();
        };
        if (path) {
            root.getDirectory(path, {}, read, failed);
        } else {
            read(root);
        }
    });
}

function below(filename, root) {
    const parts = filename.split(/[\\/]/);
    return parts
        .map((part, at) => (part === root ? parts.slice(at + 1).join("/") : ""))
        .filter(Boolean)
        .reverse();
}

async function located(filename) {
    for (const path of below(filename, folder.entry.name)) {
        try {
            return { path, blob: await fileAt(folder.entry, path) };
        } catch {
            continue;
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
    for (const entry of near.filter((one) => wasm_bindgen.describes(one.name, name))) {
        await addList(check, inside ? `${inside}/${entry.name}` : entry.name);
    }
}

async function checkFromFolder(item) {
    const found = await located(item.filename);
    if (!found) {
        return trouble(item.filename, "it is not inside the folder you dropped");
    }
    const check = await hashed(found.blob, item.filename);
    await addLists(check, found.path);
    return judged(check, item);
}
