# How to contribute to the age libraries

## Localization

Locale files are stored in the `age/i18n/` directory. Check
there to see if your locale already exists!

We use [Fluent](https://projectfluent.org/) for localization; check that website
for details about the format. In general, strings look like this:

```fluent
some-unique-identifier = Translate the content on this side of the '=' symbol.
another-unique-identifier =
    This is a multiline string that can contain one or more paragraphs. Like
    above, the 'another-unique-identifier =' part is not translated, but this
    text is.

    Individual paragraphs should be line-wrapped at roughly the same number of
    characters as the corresponding English text, so that it looks roughly the
    same. Remember that {-terms} and {$variables} won't necessarily be the same
    length once filled in.
```

To update strings for an existing locale `your-locale`:
- Compare `age/i18n/en-US/age.ftl` with `age/i18n/your-locale/age.ftl`, and copy
  over any missing strings (look for unique identifiers that don't appear in the
  file for `your-locale`).

- Translate the copied strings, preserving placeholders and terms.

For a new locale, copy the English catalog into a new locale directory
under `age/i18n/`. After changing English messages, run
`python3 age/i18n/generate_english.py` and include `age/src/english.rs` in
the same commit. Consumers do not need Python to build the library.
