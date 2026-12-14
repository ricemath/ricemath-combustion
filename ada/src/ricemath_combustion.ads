with Interfaces;
with Ada.Unchecked_Conversion;
with Ada.Strings.Fixed;

package Ricemath_Combustion
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";
   subtype Iteration_Count is Interfaces.Unsigned_32;
   type Status_Kind is
     (Success,
      Invalid_Input,
      Out_Of_Range,
      No_Solution,
      No_Convergence,
      Singular);

   --  Text borrows caller storage, as Rust borrows static strings.
   Empty_Text : aliased constant String := "";
   type Text is not null access constant String;
   type Error (Kind : Status_Kind := Success) is record
      Name   : Text := Empty_Text'Access;
      Reason : Text := Empty_Text'Access;
      case Kind is
         when No_Convergence =>
            Iterations : Iteration_Count := 0;

         when others =>
            null;
      end case;
   end record;

   function Message (Fault : Error) return String
   is (case Fault.Kind is
         when Success        => "",
         when Invalid_Input  =>
           "invalid input " & Fault.Name.all & ": " & Fault.Reason.all,
         when Out_Of_Range   =>
           Fault.Name.all
           & " is outside the temperature range of the species data",
         when No_Solution    => "no solution: " & Fault.Reason.all,
         when No_Convergence =>
           "no convergence after "
           & Ada.Strings.Fixed.Trim
               (Iteration_Count'Image (Fault.Iterations), Ada.Strings.Left)
           & " iterations",
         when Singular       => "the linear system is singular")
   with
     Pre =>
       Fault.Name'First = 1
       and then Fault.Reason'First = 1
       and then Fault.Name'Length <= Natural'Last / 2 - 100
       and then Fault.Reason'Length <= Natural'Last / 2 - 100;

   type Batch_Error_Kind is (Length_Mismatch);
   type Batch_Error (Kind : Batch_Error_Kind := Length_Mismatch) is record
      Input  : Natural;
      Output : Natural;
   end record;

   --  Numeric instances use floating point arithmetic outside SPARK.
   generic
      type Real is digits <>;
   package Numerics with SPARK_Mode => Off is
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
         T, N_Total : Real;
         Iterations : Iteration_Count;
      end record;
      type Rocket is record
         T_Chamber, T_Throat, Pt_Pc, T_Exit               : Real;
         Velocity_Exit, Area_Ratio, Cstar, Cf, Isp_Vacuum : Real;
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
         T_Low, T_Mid, T_High : Real;
         Low, High            : Coefficients_7;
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
   private
      function To_Float is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
      function To_Double is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
      --  IEEE special values need representation operations outside SPARK.
      function NaN return Real
      is (if Real'Size = 32
          then Real (To_Float (16#7FC0_0000#))
          else Real (To_Double (16#7FF8_0000_0000_0000#)));
      function Is_Nan (Value : Real) return Boolean
      is (Value /= Value);
   end Numerics;

   package Single is new Numerics (Float);
   package Double is new Numerics (Long_Float);
end Ricemath_Combustion;
