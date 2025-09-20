Hew
---

A language for defining and expressing configuration data.

- JSON superset
- Gradually typed

## Types

### Collections

- Structs
- Arrays

### Scalars

- int
- uint
- float
- bool
- string (immutable)

## Valid Hew

Any JSON will be valid in Hew. Additionally, Hew supports unquoted object keys for cleaner syntax.

```json
{
    "valid": "hue",
    "also": ["valid", "hue"]
}
```

```hew
{
    valid: "hue",
    also: ["valid", "hue"]
}
```

### Unquoted Keys

Object keys can be unquoted when they are valid identifiers (start with letter, underscore, or $, followed by letters, numbers, underscores, or $). Use quotes when keys contain special characters:

```hew
{
    name: "John",
    age: 30,
    "special:key": "requires quotes",
    user_id: 123,
    $private: "valid",
    _internal: "also valid"
}
```

### Comments

Hew supports both line comments and block comments:

```hew
{
    // Line comment
    name: "John", // Inline comment

    /* Block comment */
    age: 30, /* Inline block comment */

    /*
     * Multi-line
     * block comment
     */
    active: true
    // Comments work everywhere
}
```

**Comment Rules:**
- Line comments (`//`) extend to the end of the line
- Block comments (`/* */`) can span multiple lines
- Comments can appear before/after any value
- Line comments consume everything to end of line (including syntax characters)

## Command Line Tool

Hew includes a command line tool for evaluating Hew files:

### Installation

```bash
cargo install --path .
```

### Usage

```bash
# Show help
hew

# Evaluate a Hew file and output JSON
hew eval config.hew

# Pretty-print the JSON output
hew eval config.hew --pretty

# Validate a Hew file without outputting JSON
hew validate config.hew

# Validate with verbose output
hew validate config.hew --verbose

# Get help for specific commands
hew eval --help
hew validate --help
```

### Examples

```bash
# Basic evaluation
$ hew eval examples/sample.hew
{"project":{"name":"Hew Language","version":"0.1.0"}...}

# Pretty-printed output
$ hew eval examples/sample.hew --pretty
{
  "project": {
    "name": "Hew Language",
    "version": "0.1.0",
    "description": "A JSON superset with gradual typing"
  },
  ...
}

# Validate syntax only
$ hew validate examples/sample.hew
Valid

# Validate with detailed output
$ hew validate examples/sample.hew --verbose
Validating file: examples/sample.hew
File size: 245 bytes
✓ File is valid Hew syntax

# Validation failure example
$ hew validate broken.hew
Invalid: Parse error: unterminated string
```

The CLI tool:
- ✅ Validates file extensions (warns if not `.hew`)
- ✅ Provides clear error messages for parse failures
- ✅ Supports pretty-printing for readable output
- ✅ Syntax validation without JSON output
- ✅ Maintains 100% JSON compatibility

### Type Definitions

```
(foo): {
    field_required:              string
    field_required_with_default: float | 0.5
    field_optional?:             int | 3
}


// The following expression:
foo({
   field_required: "provided" 
})
// evaluates to {"field_required": "provided", "field_required_with_default": 0.5}

// The following expression:
foo({
   field_required: "provided",
   field_optional: 3,
})
// evaluates to: {"field_required": "provided", "field_required_with_default": 0.5, "field_optional": 3}
```

### Resuable Types

```
(foo): {
    field_required:              string
    field_required_with_default: float | 0.5
    field_optional?:             int | 3
}

(bar): {
    is_a_foo: (foo)
}


// The following expression:
bar({
   is_a_foo: foo({ field_required: "provided" })
})
// evaluates to {"is_a_foo": {"field_required": "provided", "field_required_with_default": 0.5}}
```
