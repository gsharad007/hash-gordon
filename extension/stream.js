"use strict";

// WHY: a piece is passed on before it is hashed, so a failure here never shortens the file
function passedOn(filter, sum) {
    return (event) => {
        const piece = new Uint8Array(event.data.slice(0));
        filter.write(event.data);
        sum.check.update(piece);
        sum.bytes += piece.length;
    };
}

function closed(filter, sum) {
    filter.close();
    return sum;
}

function ended(filter, sum) {
    return new Promise((done, failed) => {
        filter.ondata = passedOn(filter, sum);
        filter.onstop = () => done(closed(filter, sum));
        filter.onerror = () => failed(new Error(filter.error));
    });
}

function hashStream(details) {
    const filter = browser.webRequest.filterResponseData(details.requestId);
    const hashing = ended(filter, { check: new wasm_bindgen.Check(), bytes: 0 });
    // WHY: whoever waits for the download reads the failure, if anyone does
    hashing.catch(() => {});
    return hashing;
}
