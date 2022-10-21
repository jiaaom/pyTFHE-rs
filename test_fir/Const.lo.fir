circuit Const :
  module Const :
    input clock : Clock
    input reset : UInt<1>
    output io_c : UInt<8>

    io_c <= UInt<8>("h0") @[Const.scala 10:8]
