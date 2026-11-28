# rebecca

an interpreted programing language named rebecca. written in rust for fun.

## running

```
cargo run -- hello.preem
```

## the language so far

### types

every value has a real type, and it must match where it is used.

| keyword | type | literal |
|---|---|---|
| `just_int_preem` | 32-bit integer | `42` |
| `just_float_preem` | float | `3.5` |
| `just_bool_preem` | boolean | `nova` / `flatline` |
| `just_string_preem` | string | `"hi choom"` |
| `just_void_preem` | no value, for gigs that return nothing | — |

`just_void_preem` is only for a gig's declared return type. it can't be used
for a variable or parameter.

### variables

```
just_int_preem x = 10;
just_float_preem price = 3.5;
just_string_preem greeting = "hi choom";
just_bool_preem alive = nova;
```

Reassign an existing variable with a bare name. the new value must have the
same type:

```
x = x + 1;
```

### printing

`boom` is print. takes an expression, prints it. strings go in `" "`.

```
boom(x + 5);
boom("hello choom");
boom(price);
```

### math

`+` `-` `*` `/` with normal precedence (`*` `/` bind tighter than `+` `-`).
math works on `just_int_preem` with ints, and on `just_float_preem` with floats.
types don't mix, so `1 + 2.0` is an error — use `1.0 + 2.0`. `+` also joins two
strings. division by zero is an error.

```
boom(2 + 3 * 4);
boom(10 - 6 / 2);
boom(9.0 / 2.0);
```

that prints `14`, `7` and `4.5`.

### booleans and comparisons

`nova` is true, `flatline` is false. `!` negates a bool.
`==` `!=` `<` `>` `<=` `>=` compare ints with ints, or floats with floats.
`==` and `!=` work on any type, but both sides must be the same type.

```
just_bool_preem alive = nova;
boom(!flatline);
boom(10 > 3);
boom("choom" == "choom");
```

### conditionals

`huh` is if, `whatif` is else-if, `nah` is else. conditions must be
`nova` or `flatline` (or an expression that gives one). blocks use `{ }`.

```
huh (score >= 90) {
    boom("preem");
} whatif (score >= 50) {
    boom("ok choom");
} nah {
    boom("flatline");
}
```

### loops

`keepAtIt` is a while loop. `stopIt` breaks out of the nearest loop.

```
just_int_preem i = 0;
keepAtIt (nova) {
    i = i + 1;
    huh (i == 3) { stopIt; }
}
boom(i);
```

that prints `3`. the language has no comment syntax yet, so keep `.preem` files
free of `//` lines.

### functions (gigs)

parameters are typed, and **every gig must declare its return type** after
`->`. a gig that returns nothing declares `-> just_void_preem` and uses a bare
`sendBack;`. gigs can call themselves.

```
gig add(just_int_preem a, just_int_preem b) -> just_int_preem {
    sendBack a + b;
}
boom(add(20, 22));

gig fact(just_int_preem n) -> just_int_preem {
    huh (n == 0) { sendBack 1; }
    sendBack n * fact(n - 1);
}
boom(fact(5));
```

that prints `42` then `120`. a void gig looks like this:

```
gig announce(just_string_preem text) -> just_void_preem {
    boom(text);
    sendBack;
}
announce("gig done");
```

### type safety

the interpreter checks types as it runs and stops with an error when:

- a declared variable is given a value of another type
- an assignment changes a variable to another type
- a gig is called with an argument of the wrong type (or the wrong count)
- a gig has no `->` return type, or `sendBack` returns the wrong type
- a non-void gig falls off the end without `sendBack`
- math/comparisons mix types, or a condition isn't a bool

## examples

`hello.preem` is the small original example. `features.preem` uses every
keyword above.

```
$ cargo run -- features.preem
42
----------------
hello choom
5.0
4.5
true
true
false
true
true
true
true
preem
ok choom
flatline
3
42
120
7.0
gig done
```
