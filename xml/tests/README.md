# Tests of xml

| File | Looks at |
|---|---|
| `../*.sn` | a document and back, records, errors |
| `hostile.sn` | each limit and refusal, shown to fire |
| `writing.sn` | escaping, namespaces, layout, canonical form, the streaming writer |
| `records.sn` | what maps to what |
| `fuzz.sn` | any bytes, assembled pieces, a stream against the whole, records |
| `suite.sn` | the W3C conformance suite, which is not in this repository |

## W3C conformance suite

From <https://www.w3.org/XML/Test/xmlts20130923.tar.gz>. It is not copied here: James Clark's part
may be passed on only as the unchanged archive, and the parts of Sun and IBM reserve their rights.

```sh
snacc run xml/tests/suite.sn -- path/to/xmlconf
```

The runner reads with `Limits(expand = 64 MiB, depth = 10000)`.

| | Agrees |
|---|---|
| valid, accepted | 687 of 728 |
| invalid, accepted (we do not validate) | 218 of 229 |
| not well formed, refused | 966 of 1017 |
| expected output, equal | 307 of 341 |
| optional errors | 27, not counted |
| only for XML 1.1 or editions before the fifth | 311, not run |

### Differences

- **51 not well formed, accepted.** All need an external DTD or entity, which is never loaded, or
  the expansion of a parameter entity, which is never done.
- **41 valid, refused.** 16 refer to an external entity. 10 have an entity that holds markup. 9
  use an entity declared through a parameter entity or an external subset. 6 are tests of XML
  without namespaces (a colon in a name or a target).
- **11 invalid, refused.** 6 external, 2 markup, 2 without namespaces, 1 needs a parameter entity.
- **34 outputs.** 33 lack what an external subset or a parameter entity would have added. In one a
  processing instruction stands inside the DTD, which is not an event.

The expected outputs begin with a DOCTYPE that lists notations. Notations are not kept, so the
runner strips it.

## Against libxml2

20000 random and damaged documents, each read by this package, by `lxml` and by `xmllint`:

| | Documents |
|---|---|
| both accept | 8456: 8439 same canonical form, 0 different, 17 `lxml` cannot canonicalize |
| both refuse | 11418 |
| only this package accepts | 62 |
| only `lxml` accepts | 64 |

Only we accept mostly relative or damaged namespace URIs. Only `lxml` accepts encodings other than
UTF-8 and UTF-16, external entities, which it skips, what `expand = 0` refuses, and a few
things of the DTD that XML does not allow.

## Throughput

MB/s on one core of a laptop (x86_64) that was also doing other work, best of 5, so take the
ratios and not the numbers. The feed is 21 MB of Atom, the SVG 13 MB of paths with attributes.

| | snacc xml | quick-xml 0.38 | roxmltree 0.21 | Go 1.26 `encoding/xml` | lxml |
|---|---|---|---|---|---|
| events, feed / SVG | 75 / 52 | 304 / 196 | | 44 / 34 | |
| tree, feed / SVG | 67 / 43 | | 100 / 174 | | 118 / 71 |
| record, feed | 33 | 135 | | 44 | |
| print a tree, feed / SVG | 87 / 53 | | | | |

The time is spread: about 120 instructions a byte, most of them in making and dropping the strings
of names and the results that carry events. There is no one place to fix.
