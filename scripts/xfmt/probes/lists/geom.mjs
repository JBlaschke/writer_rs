// T112's HTML list geometry (design.md §0.4, acceptance criterion 2).
//
//     node scripts/xfmt/probes/lists/geom.mjs page.html out.json \
//         [--media print|screen] [--width px]
//
// For each `li` of the document: its depth, where its text starts, its
// marker's border box (`::marker`, through DOM.getBoxModel) and its
// checkbox's; for each `dt`, `dd`, `blockquote` and `hr`: its box and
// where its text starts. Lengths are in pt from the content edge of
// `[data-writer-document]`, so they compare with the PDF's from the left
// margin (tests/typst_lists.rs).
import { writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { evaluate, load, withChrome } from "../../cdp.mjs";

const PT = 0.75;
const args = process.argv.slice(2);

function option(name, fallback) {
    const at = args.indexOf(name);
    return at < 0 ? fallback : args.splice(at, 2)[1];
}

const media = option("--media", "print");
const width = Number(option("--width", "605"));
const [input, output] = args;

// Evaluated in the page: px from the document's content edge.
const READ = `(() => {
    const root = document.querySelector("[data-writer-document]");
    const style = getComputedStyle(root);
    const edge = root.getBoundingClientRect().left
        + parseFloat(style.paddingLeft) + parseFloat(style.borderLeftWidth);
    const text = element => {
        const walker = document.createTreeWalker(
            element, NodeFilter.SHOW_TEXT
        );
        while (walker.nextNode()) {
            const node = walker.currentNode;
            const at = node.textContent.search(/\\S/);
            if (at < 0) continue;
            const range = document.createRange();
            range.setStart(node, at);
            range.setEnd(node, at + 1);
            const rect = range.getClientRects()[0];
            if (rect) {
                const words = node.textContent.trim().split(/\\s/);
                return { text: words[0], x: rect.left - edge };
            }
        }
        return { text: null, x: null };
    };
    const depth = element => {
        let found = 0;
        for (let up = element.parentElement; up && up !== root;
                up = up.parentElement) {
            if (up.tagName === "UL" || up.tagName === "OL") found++;
        }
        return found;
    };
    const items = [...root.querySelectorAll("li")].map(li => {
        const box = li.querySelector(":scope > input, :scope > p > input");
        const rect = box && box.getBoundingClientRect();
        return {
            depth: depth(li), list: li.parentElement.tagName, ...text(li),
            checkbox: rect && [rect.left - edge, rect.right - edge]
        };
    });
    const blocks = [...root.querySelectorAll("dt, dd, blockquote, hr")]
        .map(element => {
            const rect = element.getBoundingClientRect();
            return {
                tag: element.tagName, left: rect.left - edge,
                height: rect.height, ...text(element)
            };
        });
    return { edge, items, blocks };
})()`;

await withChrome({}, async page => {
    await page.send("Emulation.setEmulatedMedia", { media });
    await page.send("Emulation.setDeviceMetricsOverride", {
        width, height: 1100, deviceScaleFactor: 1, mobile: false
    });
    await load(page, pathToFileURL(resolve(input)).href);
    const found = await evaluate(page, READ);
    // The markers' boxes, in the order of querySelectorAll above.
    const { root } = await page.send("DOM.getDocument", {
        depth: -1, pierce: true
    });
    const items = [];
    const collect = (node, inside) => {
        const attributes = node.attributes ?? [];
        inside ||= attributes.includes("data-writer-document");
        if (inside && node.nodeName === "LI") items.push(node);
        for (const child of node.children ?? []) collect(child, inside);
    };
    collect(root, false);
    for (const [at, node] of items.entries()) {
        for (const pseudo of node.pseudoElements ?? []) {
            if (pseudo.pseudoType !== "marker") continue;
            const { model } = await page.send("DOM.getBoxModel", {
                nodeId: pseudo.nodeId
            });
            const quad = model.border;
            found.items[at].marker = [
                quad[0] - found.edge, quad[2] - found.edge
            ];
        }
    }
    const pt = value => Math.round(value * PT * 100) / 100;
    const lengths = value => Array.isArray(value) ? value.map(pt)
        : typeof value === "number" ? pt(value) : value;
    for (const record of [...found.items, ...found.blocks]) {
        for (const key of ["x", "left", "height", "marker", "checkbox"]) {
            if (key in record) record[key] = lengths(record[key]);
        }
    }
    delete found.edge;
    writeFileSync(output, JSON.stringify(found, null, 1) + "\n");
});
