with Ada.Text_IO;
with Combustion_Example;

procedure Show_Example is
   procedure Put (Line : String);
   procedure Put (Line : String) is
   begin
      Ada.Text_IO.Put_Line (Line);
   end Put;
begin
   Combustion_Example.Run (Put'Access);
end Show_Example;
