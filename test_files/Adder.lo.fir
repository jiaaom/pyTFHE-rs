circuit Adder :
  module Adder :
    input clock : Clock
    input reset : UInt<1>
    input io_a : UInt<8>
    input io_b : UInt<8>
    output io_c : UInt<8>

    node _io_c_T = add(io_a, io_b) @[Adder.scala 14:18]
    node _io_c_T_1 = tail(_io_c_T, 1) @[Adder.scala 14:18]
    io_c <= _io_c_T_1 @[Adder.scala 14:10]
