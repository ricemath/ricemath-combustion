with Ricemath_Combustion;
with Ricemath_Combustion_Linalg;
with Ricemath_Combustion_Rocket_Gamma;

package body Combustion_Example is
   package D renames Ricemath_Combustion.Double;
   package Gas is new Ricemath_Combustion_Rocket_Gamma (Long_Float);
   package Dense is new Ricemath_Combustion_Linalg (Long_Float, D);
   use type Ricemath_Combustion.Status_Kind;

   procedure Run (Put : not null Line_Writer) is
      Cstar  : Long_Float;
      Cf     : Long_Float;
      Mach   : Long_Float;
      Shock  : Gas.Shock_Values;
      A      : D.Real_Array (1 .. 4) := [2.0, 1.0, 1.0, 3.0];
      B      : D.Real_Array (1 .. 2) := [5.0, 10.0];
      Flat   : D.Real_Array (1 .. 4) := [1.0, 2.0, 2.0, 4.0];
      Rhs    : D.Real_Array (1 .. 2) := [1.0, 2.0];
   begin
      if Gas.Characteristic_Velocity (1.2, 350.0, 3500.0, Cstar).Kind
        = Ricemath_Combustion.Success
      then
         Put ("cstar =" & Long_Float'Image (Cstar));
      end if;
      if Gas.Thrust_Coefficient (1.2, 0.01, 0.0, 10.0, Cf).Kind
        = Ricemath_Combustion.Success
      then
         Put ("cf =" & Long_Float'Image (Cf));
      end if;
      if Gas.Mach_From_Area_Ratio (1.4, 2.0, True, Mach).Kind
        = Ricemath_Combustion.Success
      then
         Put ("mach =" & Long_Float'Image (Mach));
      end if;
      if Gas.Normal_Shock (1.4, 2.0, Shock).Kind
        = Ricemath_Combustion.Success
      then
         Put ("p2/p1 =" & Long_Float'Image (Shock (2)));
      end if;
      if Dense.Solve_Dense (2, A, B).Kind = Ricemath_Combustion.Success then
         Put ("x =" & Long_Float'Image (B (1)) & Long_Float'Image (B (2)));
      end if;
      Put (Ricemath_Combustion.Error_Text (Dense.Solve_Dense (2, Flat, Rhs)));
   end Run;
end Combustion_Example;
