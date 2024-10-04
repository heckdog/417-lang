#!/bin/bash

# Get the path to the parser if it is on the current $PATH
parse=$(command -v parse)

# And if the parser is not found on the path, use this path.
# CHANGE THIS TO SUIT YOUR ENVIRONMENT:
parse=../parser/parse

# ------------------------------------------------------------------

# EXAMPLE TEST: This is a single test that parses input, then pipes
# the output to the interpreter via the run.sh script.

$parse <<< '123' | ./run.sh
code=$?
if [[ code -ne 0 ]]; then
    echo "Error"
    exit $code
fi

# ------------------------------------------------------------------

# A better approach than the one above is be to define a test
# function.  Bash functions are ugly, but we only need two of them.

function ok {
    $parse <<< ${@} | ./run.sh
    code=$?
    if [[ $code != 0 ]]; then
	# Interpreter (or parser) should have displayed an error
	# message for the user, so all we do here is exit
	exit $code
    fi
}

function err {
    $parse <<< ${@} | ./run.sh
    code=$?
    if [[ $code == 0 ]]; then
	echo "Interpreter (and parser) succeeded but should not have!"
	echo "Input was: " ${@}
	exit -1
    fi
}

# working cases
ok '123'
ok 'x'
ok '"hi"'
ok '{123; 456}'
ok 'cond (true => 5)'
ok 'cond (false => -1) (true => 5)'
ok 'cond (true => 5) ("hi" => 6) '

# error cases
err 'y'
err '{lambda(x){y}(1)}'
err 'cond (add(1,1) => -1) (true => 5)'

# extra tests
./tests/cp3test.sh
