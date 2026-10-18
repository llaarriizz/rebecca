# rebecca
an interpreted programing language named rebecca. written in rust for fun.

## running

```
cargo run -- hello.preem
```

## the language so far

### types

| keyword | type |
|---|---|
| `just_int_preem` | int |
| `just_float_preem` | float (parsed, not evaluated yet) |
| `just_bool_preem` | bool (parsed, not evaluated yet) |
| `just_string_preem` | string |

### variables

```
just_int_preem x = 10;
just_string_preem greeting = "hi choom";
```

### printing

`boom` is print. takes an expression, prints it. strings go in `" "`.

```
boom(x + 5);
boom("hello choom");
```

### math

`+` `-` `*` `/` with normal precedence (`*` `/` bind tighter than `+` `-`).
math only works on `just_int_preem`, choom.

```
boom(2 + 3 * 4);
boom(10 - 6 / 2);
```

```
14
7
```

## planned keywords

from `LANG.md`, not implemented yet:

| keyword | meaning |
|---|---|
| `nova` | true |
| `flatline` | false |
| `huh` | if |
| `whatif` | if else |
| `nah` | else |
| `stopIt` | break |
| `gig` | function |

## example

```
just_int_preem x = 10;
just_int_preem y = 32;
boom(x + y);
boom(x * y - 2);
boom("strings work now choom");
```

```
$ cargo run -- hello.preem
42
318
strings work now choom
```
