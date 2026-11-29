// Normal builds never evaluate the oracle calls in numbering.typ.
#let oracle-on = sys.inputs.at("writer-oracle", default: "0") == "1"

// Notes' labels and the bibliography's heading (`<refs>`, T115) are writer's
// anchors, not document labels.
#let oracle(kind, it, number) = {
    let anchor = it.has("label") and (
        str(it.label).starts-with("writer-fn-") or str(it.label) == "refs"
    )
    if it.has("label") and not anchor {
        [#metadata((kind: kind, label: str(it.label), number: number))#label(
            "writer-oracle-" + str(it.label)
        )]
    }
}

#let figure-kind(it) = {
    if it.kind == table { "table" }
    else if it.kind == raw { "listing" }
    else { "figure" }
}
