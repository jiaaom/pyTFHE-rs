# TNFS

## Install Python Binding for TNFS
Prepare Environment
```bash
sudo apt install patchelf
conda create -n tnfs python=3.9.13
conda activate tnfs
pip install maturin
```

Build and Install
```bash
git clone git@github.com:Entropy-xcy/tnfs.git
cd tnfs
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
