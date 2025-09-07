# PyTFHE Rust Support Library

This is the support library (Graph, IR, Scheduler) optimized for performance in Rust. 

## Install Python Binding
Prepare Environment
```bash
sudo apt install patchelf # or sudo dnf install patchelf
conda create -n pytfhe python=3.9.13 # 3.12 is also supported
conda activate pytfhe
pip install maturin
```

Build and Install
clone this repo
```bash
cd pyTFHE-rs

cd ..
# under tnfs directory
cargo build --release

# Install maturin
uv tool install maturin

# Install binding, make sure conda env is activated
maturin develop
```

## Test binding is working
```python
import tnfs
print(tnfs.py_greedy_scheduler)
```
