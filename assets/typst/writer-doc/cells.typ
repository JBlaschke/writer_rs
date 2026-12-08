#import "design.typ": *

// A prompt, "In [1]:" or "Out [1]:" (D29): a line in `Cell Prompt`'s style
// (`fonts.mono` at 0.75em in `colors.muted`) kept with the part below it,
// with that style's spaces, a paragraph's where it sets none (none above, P
// below), as Word's `Cell Prompt` paragraph and printed HTML's prompt.
#let cell-prompt(name, count) = context {
    let design = design-state.get()
    if design == none { design = writer-design }
    let spec = design-style(design, "Cell Prompt")
    let rules = style-rules(design, spec, inherited-pitch())
    let modelled = type(text.top-edge) == length
    let after = style-value(spec, "space_after")
    let spaces = rules.block
    let _ = spaces.remove("below", default: none)
    block(
        width: 100%, ..spaces, sticky: true,
        below: if after != none { after * 1pt }
            else if modelled { par.spacing } else { auto },
        {
            set text(..rules.text)
            set par(..rules.par, ..if "top-edge" in rules.text {
                (leading: 0pt)
            })
            name + " [" + if count == none { " " } else { str(count) } + "]:"
        }
    )
}

// `output` with a code block's spaces at an edge where a table
// (`writer-table`, after its mark) starts or ends it: none above and the
// block space in effect (P) below, as marks too (`block-layout`); `output`
// itself when neither edge is a table's. Only the table at the edge takes
// them: one further in keeps `[design.table]`'s.
#let table-edge(output) = {
    // `body` with `wrap` applied to the table at its edge `at` (0 for the
    // first block, -1 for the last), whose mark `key` stands at that edge
    // beside it, or `none` when the edge is not a table's.
    let edge(body, at, key, wrap) = {
        if type(body) != content { return none }
        let kind = body.func()
        if kind == styled-content {
            let child = edge(body.child, at, key, wrap)
            return if child == none { none } else {
                styled-content(child, body.styles)
            }
        }
        if kind != content-sequence { return none }
        let children = body.children
        let blocks = range(children.len()).filter(
            i => children.at(i).func() not in blank-content
        )
        if blocks.len() == 0 { return none }
        let i = blocks.at(at)
        let child = children.at(i)
        if child.func() == metadata {
            let value = child.value
            if type(value) != dictionary { return none }
            if type(value.at(key, default: none)) != dictionary { return none }
            // `writer-table`'s marks stand right beside its table.
            let table = if at == 0 { i + 1 } else { i - 1 }
            if table < 0 or table >= children.len() { return none }
            children.at(table) = wrap(children.at(table))
            return children.join()
        }
        let inner = edge(child, at, key, wrap)
        if inner == none { return none }
        children.at(i) = inner
        children.join()
    }
    let above(table) = {
        show <writer-table>: set block(above: 0pt)
        table
    }
    let below(table) = context {
        let below = block.below
        show <writer-table>: set block(below: below)
        table
    }
    let started = edge(output, 0, "writer-above", above)
    let spaced = if started == none { output } else { started }
    let ended = edge(spaced, -1, "writer-below", below)
    if started == none and ended == none { return output }
    if ended != none { spaced = ended }
    [#if started != none { metadata((writer-above: none)) }#spaced#if (
        ended != none
    ) { metadata((writer-below: auto)) }]
}

// A notebook cell (T113): the input, then each output, P apart, as code
// blocks are (C22; `[notebook] show_prompts`' prompts above the input and
// above a result output with a count, D29, when `prompts` is true). `kinds`
// names each output's kind as writer read it: "stdout" or "stderr" for a
// stream, "error", "display" or "result"; a standard error or error output
// takes the error frame of `code-frame` (C23). A list item that starts with
// a prompted cell carries the prompt's space above out of the item (its
// mark), and one that ends with a cell the space below its last part. An
// output that starts or ends with a table (`writer-table`) has a code
// block's spaces there instead of `[design.table]`'s (C39): none above and
// the body's block space (P) below, also out of a list item (`table-edge`).
#let code-cell(
            index: 0, count: none, lang: "", input: none, prompts: false,
            kinds: (), ..outputs
        ) = {
    let parts = ()
    if input != none {
        if prompts { parts.push(cell-prompt("In", count)) }
        parts.push(input)
    }
    for (at, output) in outputs.pos().enumerate() {
        let kind = kinds.at(at, default: "display")
        if parts.len() > 0 { parts.push(parbreak()) }
        if prompts and kind == "result" and count != none {
            parts.push(cell-prompt("Out", count))
        }
        parts.push(if kind in ("stderr", "error") {
            show raw.where(block: true): it => {
                if it.at("label", default: none) == <writer-error> { it }
                else { [#it<writer-error>] }
            }
            output
        } else { table-edge(output) })
    }
    if parts.len() == 0 { return }
    if prompts and input != none {
        parts.insert(0, metadata((writer-above: "Cell Prompt")))
    }
    parts.join()
}

// The provider supplies saved content; this helper never executes notebook
// code.
#let include-notebook(
            file, cells: auto, tags: none,
            hide-input: auto, hide-output: auto
        ) = {
    if type(file) != path {
        panic(
            "include-notebook: pass path(\"x.ipynb\") instead of " + repr(file)
        )
    }
    let refs = if cells == auto {
        none
    } else if type(cells) == array {
        cells
    } else {
        (cells,)
    }
    if refs != none {
        for reference in refs {
            if not ((type(reference) == int and reference >= 0)
                or type(reference) == str) {
                panic(
                    "include-notebook: invalid cell reference "
                    + repr(reference)
                )
            }
        }
    }
    let selected-tags = if tags == none {
        none
    } else if type(tags) == str {
        (tags,)
    } else if type(tags) == array {
        tags
    } else {
        panic("include-notebook: invalid tags value " + repr(tags))
    }
    if selected-tags != none {
        for tag in selected-tags {
            if type(tag) != str {
                panic("include-notebook: invalid tag " + repr(tag))
            }
        }
    }
    for (name, value) in (
        ("hide-input", hide-input), ("hide-output", hide-output)
    ) {
        if value != auto and type(value) != bool {
            panic("include-notebook: invalid " + name + " value " + repr(value))
        }
    }

    // Content fields are evaluated eagerly by the generated module.
    import file: writer-cells
    let selected = ()
    if refs != none {
        for reference in refs {
            let found = writer-cells.find(c => if type(reference) == int {
                c.index == reference
            } else {
                c.id == reference
            })
            if found == none {
                panic(
                    "include-notebook: cell " + repr(reference)
                    + " was not found or is removed"
                )
            }
            selected.push(found.index)
        }
    }
    for c in writer-cells {
        if (refs == none or c.index in selected) and (
            selected-tags == none or c.tags.any(tag => tag in selected-tags)
        ) {
            let body = if c.kind != "code" {
                c.body
            } else if hide-input == true and hide-output == true {
                none
            } else if hide-input == true {
                c.outputs
            } else if hide-output == true {
                c.input
            } else {
                c.body
            }
            if body != none { body }
        }
    }
}
