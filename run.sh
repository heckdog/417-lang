# Move PWD to file location - https://unix.stackexchange.com/a/295807
cd $(dirname $0)
pwd

# echo $(uname -a)

# Run interpreter -- unix
if [[ $(uname -a) == *"microsoft"* ]]; then
    ./interpreter/target/debug/interpreter.exe
else
    ./interpreter/target/debug/interpreter
fi


