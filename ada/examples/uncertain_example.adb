with Ada.Text_IO;                   use Ada.Text_IO;
with Ricemath_Combustion;           use Ricemath_Combustion;
with Ricemath_Combustion_Uncertain; use Ricemath_Combustion_Uncertain;

--  Example of docs/ada.md: one uncertain call with measured inputs.
procedure Main is
   Result : Measured_Result;
begin
   if Characteristic_Velocity
        ((1.4, 0.0), (287.0, 0.0), (3000.0, 20.0), Result).Kind
     = Success
   then
      Put_Line (Image (Result));
      Put_Line ("std dev =" & Long_Float'Image (Result.Std_Dev));
   end if;
end Main;
