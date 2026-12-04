---
title: Page breaks that make no page
# pagebreaks-invalid.md: markdown-dialect.md §5.5
---

A break inside a list item cannot start a page in the PDF.

- An item.

  :::pagebreak
  :::

  The same item.

> A quoted paragraph.
>
> :::pagebreak
> :::

The last paragraph.

:::pagebreak
:::
