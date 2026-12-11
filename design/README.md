# Design

Internal notes for maintainers: the decisions. Not published on the docs site.

- `decisions/`: one file per decision (`NNNN-<slug>.md`): context, decision, consequences.

The coverage matrix and the plan are in `parity.toml` and in the Linear document "Country names: plan".
The package is not security-sensitive: it reads no file, handles no secret, and takes no input
beyond a display locale, which it only compares with the 130 names of its data files.
