# PyTFHE Rust Support Library

This is the support library (Graph, IR, Scheduler) optimized for performance in Rust. 

## Install Python Binding for TNFS
Prepare Environment
```bash
sudo apt install patchelf
conda create -n pytfhe python=3.9.13
conda activate pytfhe
pip install maturin
```

Build and Install
clone this repo
```bash
cd pyTFHE-rs
git submodule update --init --recursive
cd tree-sitter-firrtl
# under tree-sitter-firrtl directory
npm install

cd ..
# under tnfs directory
cargo build --release

# Install binding, make sure conda env is activated
maturin develop
```

## Test binding is working
```python
import tnfs
print(tnfs.py_greedy_scheduler)
```
