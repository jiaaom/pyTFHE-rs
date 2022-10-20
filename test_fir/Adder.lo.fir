circuit Adder :
  module Adder :
    input clock : Clock
    input reset : UInt<1>
    output io_c : UInt<8>

    io_c <= UInt<8>("h0") @[Adder.scala 10:8]
