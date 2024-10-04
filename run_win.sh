# Move PWD to file location - https://unix.stackexchange.com/a/295807
cd $(dirname $0)
pwd

# Run interpreter when build in windows.
./interpreter/target/debug/interpreter.exe