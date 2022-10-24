circuit Not :
  module Not :
    input clock : Clock
    input reset : UInt<1>
    input io_a : UInt<8>
    output io_b : UInt<8>

    node _io_b_T = not(io_a) @[Adder.scala 25:13]
    io_b <= _io_b_T @[Adder.scala 25:10]
