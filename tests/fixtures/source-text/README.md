# Quotes beside the clause summaries

One table per regulation set. Each row has three cells:

- `clause_id`: the clause, which is also the paragraph of the regulation. A
  clause suffixed `-handwritten` is the second clause of its paragraph, for
  handwritten signatures executed to electronic records.
- `quote`: words of that paragraph, copied from the stored text in `../ecfr/`.
- `summary_words`: words that the summary must have to state the same duty,
  separated by `;`. `a|b` accepts either. Upper and lower case are the same.

For Part 820 the words are looked for in the title, because every summary of that
set only points to the source.

`summary_words` ties a summary to its paragraph. It does not show that the
summary names every part of the duty; compare it with the paragraph for that.
