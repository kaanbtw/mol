# mol

`mol` is a local grader for the 42 C Piscine (C00–C13). It compiles your turn-in with `cc -Wall -Wextra -Werror`, compares output with its own test suite, and checks memory errors, forbidden calls, and a few norm warnings.

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/kaanbtw/mol/main/install.sh | sh
```

The installer prints each step (platform, binary, test data, install, `PATH`), then the version it installed. It puts `mol` in `~/.local/bin` and the test data in `~/.mol`. If `~/.local/bin` is not on `PATH`, it adds it to `~/.bashrc` and `~/.zshrc` and prints the line to run for bash or zsh. Running it again prints `Updated mol 1.0.x -> 1.0.y`, or `Already up to date` when that release is already installed.

```sh
mol update
mol --version
```

`mol update` checks the latest release and, when one is newer, replaces the binary and the test data with the same steps. Replacing the binary is safe while `mol` is still running.

From a clone of this repo, `./install.sh` builds with cargo instead of downloading a release.

Remove it with `./uninstall.sh` or `mol uninstall`.

## Usage

```sh
mol                  # module detected from the current directory
mol C07              # grade C07 in the current directory
mol ex00 [ex03 ...]  # grade only those exercises
mol run C07 --path projects/c07 --strict
mol --lang fr
mol lang es          # remember the language
mol cache clear
mol --version
mol version
mol update
```

`--path` defaults to `.`. `--strict` stops at the first failing exercise. `--lang` is `en`, `fr`, or `es` for that run. Otherwise mol uses `MOL_LANG`, then `~/.mol/config`, then `LANG`.

A run prints one line per exercise (pass or fail, plus a short reason), then a details section for anything that failed or warned, then a totals line with the pass count, fail count, score, and time. On a terminal the exercises are listed immediately: a spinner sits beside the one being tested, queued rows stay dim, and a finished row turns into a pass or fail in place. A pass is green, a failure is red, a warning is yellow, and exercise names and headings are bold. `NO_COLOR` or a pipe turns the color off. Norm warnings (an unused `#include`, an extra file in the turn-in) do not change the score. A forbidden function, a crash, a timeout, or an AddressSanitizer error does. mol also warns about Norm v4.1 rules the norminette does not check: a stale 42 header, comments not in English, a `#define` that is not a constant, code in a header, and a missing Makefile rule. A Makefile that relinks on a second `make`, or that picks sources with `*.c` or `$(wildcard)`, fails the exercise. On macOS, leak checks use `leaks`.

```
mol 1.1.0 · C00

  pass  ex00  ft_putchar
  fail  ex01  ft_print_alphabet  wrong output

details

ex01 · Wrong output
  all
    expected  abcdefghijklmnopqrstuvwxyz\n
    got       abcdefghijklmnopqrstuvwxyz
                                          ^

totals  1 passed · 1 failed · 50/100 · 0.40s · warnings: none
```

`mol update` checks GitHub for a newer release. If the download fails, it prints the error and leaves the installed binary in place.

## Examples

```sh
cd c07 && mol
mol C00 --path ~/piscine/c00
mol C10 --lang en --strict
```

## Troubleshooting

**Every exercise fails, and `expected` ends in `\r\n`.** The test data was checked out with Windows (CRLF) line endings, usually because `core.autocrlf` was `true`. The repo's `.gitattributes` prevents this in new clones, and a build from a CRLF copy stops with the list of affected files. To fix a clone, run this (it discards local changes to tracked files), then rebuild:

```sh
git rm -r --cached -q . && git reset --hard
```

Or clone again with `git clone --config core.autocrlf=false https://github.com/kaanbtw/mol`.

**The live list is garbled or printed several times.** The live list redraws itself in place, and clears and redraws the screen when the terminal gets narrower. If a terminal still shows it badly, `NO_COLOR=1 mol` uses a single status line instead, and `mol 2>&1 | cat` prints plain result lines. The report at the end is the same in every mode.

**Memory checks fail to compile on Linux.** `cc -fsanitize=address` needs the AddressSanitizer runtime: install `libasan8` (or `libasan6` on older systems), or use `clang`.
