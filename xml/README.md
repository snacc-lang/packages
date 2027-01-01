# xml

XML 1.0 with namespaces for snacc: feeds, SVG, office files, SOAP, sitemaps, configuration.

```sh
snacc package add https://github.com/snacc-lang/packages --dir xml
```

```
use xml

Link := (@xml.Place.Attr href: str, @xml.Place.Content text: str = "")
Entry := (title: str, link: List(Link))
@xml.Key("feed")
@xml.Ns("http://www.w3.org/2005/Atom")
Feed := (title: str, entry: List(Entry))

titles := (text: str) -> Result(List(str)) {
    feed: Feed = xml.parse(text)?
    mut out: List(str) = []
    for one in &feed.entry { out.push(one.title) }
    Ok(out)
}
```

## Three ways in

| | |
|---|---|
| `parse(text)` | `Result(T, xml.Error)`: a record, an `xml.Element` (the root) or an `xml.Document` |
| `reader(&stream)`, `scan(text)` | `Reader`, whose `next` gives one `Event` after the other and holds one piece at a time |
| `events.read(tag)`, `events.skip()` | inside a stream: the element of this `Start` as a record or `Element`, or past it |
| `print(&value, indent = 0)` | `Result(str, xml.PrintError)`, compact, or laid out |
| `canonical(&value, comments = False)` | Canonical XML 1.0 of a whole document |
| `writer(&stream)` | `start`, `write`, `text`, `end`, `finish`, for what is too large to build |
| `from(&element)` | a record out of a tree |

A large file, record by record:

```
use std.io
use xml

Url := (loc: str)

count(R: io.Reader) := (file: &R) -> Result(int) {
    mut events := xml.reader(file)
    mut seen := 0
    while events.next() is Some(got) {
        got? is {
            Start(tag) and tag.name.local == "url" => {
                url: Url = events.read(tag)?
                if url.loc != "" { seen += 1 }
            }
            _ => ()
        }
    }
    Ok(seen)
}
```

## Names and namespaces

A name is a namespace and what stands behind the `:`. The prefix means nothing. This holds for the
tree, for records and for the canonical form, so `child("entry")` does not find an `entry` of Atom:
say `child("entry", ns)`. Without `ns` it means no namespace.

The tree has `attr(name, ns)`, `child(name, ns)`, `children(name, ns)`, `elements()`, `text()`,
`set`, `push` and `push_text`. There is no path language: two calls are as short as a path.

## Records

| Field | Is |
|---|---|
| `title: str` | the element `<title>` |
| `@xml.Place.Attr id: u32` | the attribute `id` |
| `@xml.Place.Content text: str` | the text in the element itself |
| `entry: List(Entry)` | every `<entry>`, in order, also none |
| `updated: Option(str)` | an element that may be missing, as an attribute may |
| `rights: str = "none"` | an element with this value when it is missing |
| `@xml.Place.Choice parts: List(Part)` | the elements named after the variants of `Part`, in order |
| `extra: Option(xml.Element)` | the element as a tree |

- `@xml.Key("pubDate")` names what no field can be called. `@xml.Ns("...")` gives the namespace.
  An element is in the namespace of its field, else of its type, else of the element around it. An
  attribute has none unless the field says one: `@xml.Key("lang") @xml.Ns(xml.xml_space)`.
- Values are numbers, `bool` (`true`, `false`, `1`, `0`), strings, `date.Date`, types marked with
  `record.Text`, and variants without fields. Infinity is `INF`.
- The root is named like the type, or as its `@xml.Key` says.
- What the type does not name is an error. `@xml.Ignored` in front of the type leaves it alone, for that type only: a record inside of it is as strict as its own type says. Earlier versions left those alone too.
- Errors say where, and the way there:

```test
use xml

Task := (id: u8, title: str)

test "where it is wrong" {
    got: Result(Task, xml.Error) = xml.parse("<Task>\n  <id>900</id>\n  <title/>\n</Task>")
    got is Err(error)
    and error.str() == "2:3: Task.id: 900 out of range for u8\n    <id>900</id>\n    ^"
}
```

## Safe by default

Nothing outside of the document is ever loaded: no external DTD, no external entity, no network.

| `xml.Limits` | Default | Bounds |
|---|---|---|
| `depth` | 128 | elements in each other |
| `attributes` | 256 | of one tag, and namespace declarations in force |
| `size` | 16 MiB | one piece of a stream, and an element read whole from it. A text counts every byte read for it, empty CDATA sections too |
| `expand` | 0 | what a DTD may add: entities, default attributes, changed values |

A `<!DOCTYPE>` is read and checked. With `expand = 0` a document that needs it to mean what it says
is refused and not read differently. Even when allowed, an entity that holds markup is not
expanded, and neither are parameter entities.

Bytes are UTF-8 or UTF-16, by mark and declaration. Anything else is refused by name.

## What is written

Text is escaped, and a name, comment or character that has no XML is an error and no broken file.
Prefixes are declared where a name needs one. What `print` gives compact reads back as the same
tree.

## Conformance and speed

[tests](tests/README.md) has the numbers of the W3C suite, of the comparison with libxml2, and of
throughput.
