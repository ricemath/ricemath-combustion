generic
   type Real is digits <>;
package Ricemath_Combustion.Numerics with SPARK_Mode => Off is
   --  Floating point units preserve the Rust operation order outside SPARK.
   Gas_Constant_C64 : constant Long_Float := 8.31446261815324;
   Gas_Constant     : constant Real := Real (Gas_Constant_C64);

   type Options is record
      Tol      : Real;
      Max_Iter : Iteration_Count;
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

   type Real_Array is array (Natural range <>) of Real;
   type Coefficients_7 is array (1 .. 7) of Real;
   type Coefficients_9 is array (1 .. 9) of Real;
   type Nasa7 is private;
   type Nasa9 is private;
   type Thermo is interface;
   type Thermo_Reference is access constant Thermo'Class;
   type Thermo_Array is array (Natural range <>) of Thermo_Reference;
   type System is record
      Species : access constant Thermo_Array;
      Formula : access constant Real_Array;
      B       : access constant Real_Array;
   end record;

private
   type Nasa7 is record
      T_Low, T_Mid, T_High : Real;
      Low, High            : Coefficients_7;
   end record;
   type Bounds_9 is array (1 .. 4) of Real;
   type Rows_9 is array (1 .. 3) of Coefficients_9;
   type Nasa9 is record
      Count        : Natural range 0 .. 3;
      Bounds       : Bounds_9;
      Coefficients : Rows_9;
   end record;
end Ricemath_Combustion.Numerics;
