generic
   type Real is digits <>;
package Ricemath_Combustion.Numerics with SPARK_Mode => Off is
   --  Floating point arithmetic follows the Rust operation order.
   Gas_Constant_64 : constant Long_Float := 8.314_462_618_153_24;
   Gas_Constant    : constant Real := Real (Gas_Constant_64);
   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Epsilon         : constant Real := Real'Model_Epsilon;
   Max             : constant Real := Real'Last;
   Min_Positive    : constant Real := 2.0**(Real'Machine_Emin - 1);
   Mantissa_Digits : constant Natural := Real'Machine_Mantissa;
   function NaN return Real;
   function Is_Nan (Value : Real) return Boolean;

   type Real_Array is array (Natural range <>) of Real;
   type Coefficients_7 is array (1 .. 7) of Real;
   type Coefficients_9 is array (1 .. 9) of Real;
   type Bounds_9 is array (1 .. 4) of Real;
   type Intervals_9 is array (1 .. 3) of Coefficients_9;

   type Options is record
      Tol      : Real;
      Max_Iter : Iteration_Count := 200;
   end record;
   type Equilibrium is record
      T          : Real;
      N_Total    : Real;
      Iterations : Iteration_Count;
   end record;
   type Rocket is record
      T_Chamber     : Real;
      T_Throat      : Real;
      Pt_Pc         : Real;
      T_Exit        : Real;
      Velocity_Exit : Real;
      Area_Ratio    : Real;
      Cstar         : Real;
      Cf            : Real;
      Isp_Vacuum    : Real;
   end record;
   type Scalar_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;
   type Equilibrium_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Equilibrium;

         when False =>
            Fault : Error;
      end case;
   end record;
   type Rocket_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Rocket;

         when False =>
            Fault : Error;
      end case;
   end record;

   type Thermo is interface;
   type Nasa7 is new Thermo with record
      T_Low  : Real;
      T_Mid  : Real;
      T_High : Real;
      Low    : Coefficients_7;
      High   : Coefficients_7;
   end record;
   type Nasa9 is new Thermo with record
      Count        : Natural range 1 .. 3;
      Bounds       : Bounds_9;
      Coefficients : Intervals_9;
   end record;
   type Species_Array is
     array (Natural range <>) of access constant Thermo'Class;
   type System
     (Thermo  : not null access constant Species_Array;
      Formula : not null access constant Real_Array;
      B       : not null access constant Real_Array)
   is null record;
end Ricemath_Combustion.Numerics;
