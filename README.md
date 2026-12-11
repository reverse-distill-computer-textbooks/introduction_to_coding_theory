# Introduction to Coding Theory: study guide

Original companion to **J. H. van Lint, Introduction to Coding Theory, first edition (Springer, 1982)**, Graduate Texts in Mathematics 86, [DOI 10.1007/978-3-662-07998-0](https://doi.org/10.1007/978-3-662-07998-0). The [publisher’s first-edition front matter](https://link.springer.com/content/pdf/bfm:978-3-662-07998-0/1) fixes the chapter and section order. The expanded later editions have different outlines. The guide paraphrases headings, provides its own examples and questions, and does not reproduce the textbook or its solution set. The [MIT license](LICENSE) covers original material in this repository.

- Start with the [study map](start.md) or go straight to the [chapter index](CHAPTERS.md).
- To open the searchable reader, serve this directory with `python3 -m http.server 8000` and visit [localhost:8000](http://localhost:8000/). Pinned rendering libraries are loaded from CDNs; reading raw Markdown and running examples require no CDN. This repository does not enable GitHub Pages.
- Run the paired labs with Python 3.10+ and Rust 1.82+ (edition 2021). No package dependencies.

```sh
python3 -m unittest discover -s tests -v
out=$(mktemp -d)
for lab in an_code trellis; do
  python3 "examples/python/$lab.py" || exit 1
  rustc --edition=2021 --test "examples/rust/$lab.rs" -o "$out/$lab-test" &&
    "$out/$lab-test" || exit 1
  rustc --edition=2021 "examples/rust/$lab.rs" -o "$out/$lab" &&
    "$out/$lab" || exit 1
done
```
