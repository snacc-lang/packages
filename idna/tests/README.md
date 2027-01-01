# Samples

`IdnaTestV2.txt.gz` and `NormalizationTest.txt.gz` are the files of these names of [Unicode 18.0.0](https://www.unicode.org/Public/18.0.0/), from its `idna` and its `ucd`, packed by `gzip -9n`. They are under the [Unicode License v3](https://www.unicode.org/license.txt), as are the files that the tables of the package are made from.

The tests leave out what `IdnaTestV2.txt` says about `V2` and `V3` where there is no `strict`, and about the empty label at the end. Nothing looks at its column for the transitional form.
