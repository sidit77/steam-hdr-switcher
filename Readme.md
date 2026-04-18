# Steam HDR Switcher

This tool allows you to automatically turn on HDR when launching certain Steam games and turn it off again when the game closes.

## Requirements
Windows 11 24H2

## Usage

| [**DOWNLOAD**](https://github.com/sidit77/steam-hdr-switcher/releases/latest) |
|-------------------------------------------------------------------------------|

Right click a game > Properties > General > Launch options
```
"C:\path\to\steam-hdr-switcher.exe" -- %command%
```

## Options

By default, the tool will turn on HDR on the primary monitor before launching the game and restore the previous settings after the game closes.

To change this behavior, one or more config strings can be placed before the `--` in the launch options.

Config strings have the following format: `<filter>:<start_action>:<end_action>` with the possible values:
* `filter`:
    * `primary`: Matches the primary monitor
    * `all`: Matches all monitors
    * `display<id>`: Matches the monitor with the given ID (e.g. `display1` targets Display 1)
* `start_action`:
    * `enabled`: Turns on HDR
    * `disabled`: Turns off HDR
* `end_action`:
    * `enabled`: Turns on HDR
    * `disabled`: Turns off HDR
    * `restore`: Restores the previous settings
    * `ignore`: Does nothing after the game closes

The first rule that matches any given display will be used.

### Examples
```
"C:\path\to\steam-hdr-switcher.exe" display1:enable:ignore -- %command%
```
Enables HDR on Display 1 leaves it on after the game closes.

---

```
"C:\path\to\steam-hdr-switcher.exe" primary:enable:restore all:disable:restore -- %command%
```
Enables HDR on the primary display, disables HDR on all other displays, and restores the previous settings after the game closes.

## License

MIT License
