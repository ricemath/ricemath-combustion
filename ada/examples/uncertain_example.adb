with Ada.Text_IO;                   use Ada.Text_IO;
with Ricemath_Combustion;           use Ricemath_Combustion;
with Ricemath_Combustion_Uncertain; use Ricemath_Combustion_Uncertain;

--  Page example of docs/ada.md: one uncertain call with measured inputs.
procedure Uncertain_Example is
   Result : Measured_Result;
   Stat   : Ricemath_Combustion.Status;
begin
   Stat := Characteristic_Velocity
     ((1.4, 0.0), (287.0, 0.0), (3000.0, 20.0), Result);
   if Stat.Kind = Ricemath_Combustion.Success then
      Put_Line (Image (Result));
      Put_Line ("std dev =" & Long_Float'Image (Result.Std_Dev));
   end if;
end Uncertain_Example;
