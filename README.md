# csc-417-project
Semester-long project for CSC 417

## Usage
### Build
Run `build.sh` to build the executable.
This will install Rust if it does not already exist in an Ubuntu distribution.

For any new version of the interpreter, be sure to run `build.sh` again.

If for any reason this causes problems, install Rust using rustup and run `cargo build` in the `/interpreter` folder.

### Running with Parser
As part of the requriements, you can run the interpreter using `./run.sh`. This also allows for piped-in input, so the following can be executed:
```bash
$ parse <<< "<insert 417 code here>" | ./run.sh
$ parse < "tests/cp3ex1.417" | ./run.sh
```

Alternatively, if running on Windows, you can use `./run_win.sh`. This works if you have Bash installed on Windows.
This runs an `exe` instead of a standard binary executable. It's just has a different file extension depending on the build target.

### Running Raw (No Parser)
To run, you can either run the resulting exe standalone (as a REP~~L~~) or run it with
```
$ echo "input" | ./path/to/interpreter.exe
```

Typically the path would be in `./interpreter/target/release/interpreter.exe` (assuming running from project root.)
