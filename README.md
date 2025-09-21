# Hew

A modern configuration language that's a JSON superset with gradual typing, designed for maintainable and readable configuration files.

> [!NOTE]
> I vibe coded this whole thing. Take it with a large pinch of salt.

## ✨ Features

- **100% JSON Compatible**: Any valid JSON is valid Hew
- **Unquoted Object Keys**: Cleaner syntax with `name: "value"` instead of `"name": "value"`
- **Comments**: Both `//` line comments and `/* */` block comments
- **Variables**: Reusable values with proper scoping for DRY configuration
- **Rich CLI**: Evaluation, validation, and formatting tools with colorized output
- **Gradually Typed**: Type system foundation for future type checking (planned)
- **Order Preserving**: Maintains object key insertion order

## 🚀 Quick Start

```hew
// Define reusable variables
appName = "my-awesome-app"
defaultPort = 8080
allowedHosts = ["localhost", "api.example.com"]

{
    // Clean syntax with unquoted keys
    application: {
        name: appName,           // Variable reference
        version: "1.0.0",
        debug: false
    },

    // Comments everywhere
    server: {
        port: defaultPort,       // Reuse variables
        hosts: allowedHosts,     // Arrays and objects as variables
        /* Block comments for
           multi-line explanations */
        ssl: {
            enabled = true,      // Local variable assignment
            port: 8443,
            certificate: "/path/to/cert"
        }
    }
}
```

This evaluates to clean JSON:
```json
{
  "application": {
    "name": "my-awesome-app",
    "version": "1.0.0",
    "debug": false
  },
  "server": {
    "port": 8080,
    "hosts": ["localhost", "api.example.com"],
    "ssl": {
      "port": 8443,
      "certificate": "/path/to/cert"
    }
  }
}
```

## 📋 Language Features

### JSON Compatibility

Any valid JSON is valid Hew - you can start with existing JSON files and gradually adopt Hew features:

```json
{
    "valid": "json",
    "also": ["works", "perfectly"]
}
```

```hew
{
    valid: "hew",
    also: ["cleaner", "syntax"]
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

### Variables

Hew supports variables with proper scoping to eliminate repetition and make configurations more maintainable:

```hew
// Global variables
apiHost = "api.example.com"
defaultTimeout = 30
sharedConfig = {
    retries: 3,
    logLevel: "info"
}

{
    services: {
        // Local variables in this scope
        servicePort = 8080,
        backupPort = 8081,

        primary: {
            host: apiHost,           // Global variable
            port: servicePort,       // Local variable
            timeout: defaultTimeout, // Global variable
            config: sharedConfig     // Object variable
        },

        backup: {
            host: apiHost,           // Reuse global variable
            port: backupPort,        // Different local variable
            timeout: defaultTimeout,
            config: sharedConfig     // Reuse object variable
        }
    }
}
```

**Variable Features:**
- **Global Scope**: Variables defined at document level are available everywhere
- **Local Scope**: Variables defined within objects are available in that object and nested objects
- **Any Type**: Variables can hold strings, numbers, booleans, arrays, or objects
- **Shadowing**: Local variables can override global ones in their scope
- **Assignment Syntax**: Use `=` for assignment, `:` for object properties

## 🔧 Command Line Tool

Hew includes a powerful CLI for working with Hew files, supporting evaluation, validation, and formatting.

### Installation

```bash
cargo install --path .
```

### Commands

#### `hew eval` - Evaluate to JSON
Convert Hew files to JSON with variable resolution:

```bash
# Basic evaluation
hew eval config.hew

# Pretty-printed JSON output
hew eval config.hew --pretty

# Compact JSON output
hew eval config.hew --format compact
```

#### `hew validate` - Syntax Validation
Check Hew files for syntax errors without output:

```bash
# Quick validation
hew validate config.hew

# Verbose validation with details
hew validate config.hew --verbose
```

#### `hew format` - Code Formatting
Format Hew files with consistent style:

```bash
# Format with standard whitespace
hew format config.hew

# Compact formatting (minimal whitespace)
hew format config.hew --compact

# Colorized output with ANSI escape codes
hew format config.hew --color

# Save formatted output to file
hew format config.hew --output formatted.hew
```

#### `hew help`
Get help for any command:

```bash
# General help
hew help

# Command-specific help
hew eval --help
hew format --help
```

### Examples

```bash
# Evaluate with variables resolved
$ hew eval examples/variables.hew --pretty
{
  "application": {
    "name": "my-awesome-app",
    "version": "1.2.3",
    "debug": false
  },
  "server": {
    "port": 8080,
    "host": "api.production.com",
    "maxConnections": 1000,
    "commonConfig": {
      "maxRetries": 3,
      "timeout": 30,
      "logLevel": "info"
    }
  }
}

# Validate syntax with variables
$ hew validate examples/variables.hew --verbose
Validating file: examples/variables.hew
File size: 6105 bytes
✓ File is valid Hew syntax with variables resolved

# Format with color highlighting
$ hew format examples/variables.hew --color
# Output with ANSI colors:
# - Variables in magenta
# - Strings in green
# - Numbers in cyan
# - Comments in gray

# Format messy file for cleanup
$ hew format examples/messy.hew --output clean.hew
Formatted output written to: clean.hew

# Validation error with helpful message
$ hew validate broken.hew
Parse error at line 5, column 12: Missing closing quote for string
Near: "unterminated
```

**CLI Features:**
- ✅ **Variable Resolution**: Evaluates variables with proper scoping
- ✅ **Syntax Highlighting**: Colorized output for better readability
- ✅ **Code Formatting**: Consistent style with customizable options
- ✅ **Error Messages**: Clear, helpful error reporting with line/column info
- ✅ **File Support**: Works with `.hew` and `.json` files
- ✅ **JSON Compatibility**: 100% backward compatible with existing JSON

## 🗂️ Examples

Check out the `examples/` directory for comprehensive examples:

- **`examples/variables.hew`** - Complete variable usage with scoping, objects, and arrays
- **`examples/messy.hew`** - Poorly formatted file demonstrating formatter capabilities

## 🚧 Roadmap

Hew is actively developed with these planned features:

### Type System (Planned)
```hew
// Type definitions with optional fields and defaults
(ServerConfig): {
    host: string,
    port: int | 8080,          // Default value
    ssl?: bool,                // Optional field
    timeout: float | 30.0
}

// Using types for validation
server: ServerConfig({
    host: "api.example.com",
    ssl: true
})
```

### Advanced Features (Planned)
- **Type Checking**: Static validation of configuration structure
- **Schema Validation**: Ensure configurations match expected patterns
- **Imports**: Include and compose multiple Hew files
- **Functions**: Computed values and transformations
- **Conditionals**: Environment-specific configuration

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request. For major changes, please open an issue first to discuss what you would like to change.

## 📄 License

This project is licensed under the MIT License - see the LICENSE file for details.
