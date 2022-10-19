circuit Adder :
  module Adder :
    input clock : Clock
    input reset : UInt<1>
    output io : { c : UInt<8>}

    io.c <= UInt<1>("h0") @[Adder.scala 10:8]

