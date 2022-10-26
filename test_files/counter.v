module counter(input clk, reset, output[7:0] count 
    );
reg [7:0] count;

always @(posedge clk)
begin
 count <= count + 1;
end 
assign count = count;
endmodule
