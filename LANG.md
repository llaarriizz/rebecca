# rebecca keyword map

every value has one real type: `just_int_preem` is int, `just_float_preem` is
float, `just_bool_preem` is bool, `just_string_preem` is string. values must
match wherever they are used.

## implemented

| rebecca | meaning |
|---|---|
| `just_int_preem` | int (`42`) |
| `just_float_preem` | float (`3.5`) |
| `just_bool_preem` | bool |
| `just_string_preem` | string |
| `just_void_preem` | no value, only as a gig's declared return type |
| `boom` | print |
| `nova` | true |
| `flatline` | false |

## a choom check

| rebecca | meaning |
|---|---|
| `huh` | if |
| `whatif` | else if |
| `nah` | else |

## loops and gigs

| rebecca | meaning |
|---|---|
| `stopIt` | break (out of `keepAtIt`) |
| `gig` | function, with typed parameters |
| `->` | **required** gig return type, e.g. `gig add(just_int_preem a, just_int_preem b) -> just_int_preem` |

## support syntax

these were not in the original sketch, but are needed to make `stopIt` and
`gig` useful:

| rebecca | meaning |
|---|---|
| `keepAtIt` | while loop |
| `sendBack` | return from a gig (`sendBack;` when the gig is `-> just_void_preem`) |
| `name = ...;` | reassign an existing variable, same type required |
| `{` `}` | block |
| `,` | separate gig parameters and call arguments |
| `==` `!=` `<` `>` `<=` `>=` `!` | comparisons and negation |

## type checking

checked at runtime, with an error when types don't line up:

- declared variable vs. its value
- assignment vs. the variable's type
- call arguments vs. gig parameters
- a missing `->` return type on a gig
- `sendBack` vs. the gig's `->` type
- operands of math, comparisons, and conditions

## still planned

- comments
