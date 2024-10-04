#!/bin/bash
# This script installs Rust and builds the interpreter for Ubuntu system.
# Though admittedly, it should work for any Unix system, I have only tested it on Ubuntu in the VCL.

os=$(uname -s)
kernelversion=$(uname -v)

allpassed=1
function check-for {
    for str in "$@"; do
	if [[ "$(command -v $str)" == "" ]]; then
	    printf "Not found: %s\n" "$str"
	    allpassed=0
	fi
    done
}

#
# Install dependencies for CSC 417 parser on Ubuntu 22.04:
#

# Some systems, like NCSU VCL, lack the standard set of C headers,
# which is why the libc-dev package may be needed.

if [[ $(uname -v) == *"Ubuntu"* ]]; then
    echo "On Ubuntu.  Installing dependencies now (as root)..."
    sudo curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    . "$HOME/.cargo/env"
else
    echo "Not Ubuntu.  Checking for dependencies (not installing)..."
    check-for cargo
fi

cd ./interpreter
cargo build
chmod +x ./interpreter/target/debug/interpreter