with Interfaces;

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

   --  Inline strings need no allocation or borrowed storage.
   type Status
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      Name   : String (1 .. Name_Length);
      Reason : String (1 .. Reason_Length);
      case Kind is
         when No_Convergence =>
            Iterations : Iteration_Count;

         when others =>
            null;
      end case;
   end record;

   --  The returned text must fit in the index range of String.
   function Error_Text (Value : Status) return String
   with
     Pre =>
       (case Value.Kind is
          when Invalid_Input =>
            Value.Name_Length <= Natural'Last - 16
            and then Value.Reason_Length
                     <= Natural'Last - 16 - Value.Name_Length,
          when Out_Of_Range  => Value.Name_Length <= Natural'Last - 53,
          when No_Solution   => Value.Reason_Length <= Natural'Last - 13,
          when others        => True);

   type Batch_Error_Kind is (Length_Mismatch);
   type Batch_Error (Kind : Batch_Error_Kind := Length_Mismatch) is record
      Input  : Natural;
      Output : Natural;
   end record;

   generic
      type Real is digits <>;
   package Numerics with SPARK_Mode => Off is
      --  Floating point units preserve the Rust operation order outside SPARK.
      Gas_Constant_C64 : constant Long_Float := 8.31446261815324;
      Gas_Constant     : constant Real := Real (Gas_Constant_C64);

      Epsilon : constant Real := Real'Model_Epsilon;
      Max_Value : constant Real := Real'Last;
      Min_Positive : constant Real := Real'Model_Small;
      Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
      function Nan return Real;
      function Infinity return Real;
      function From_F64 (Value : Long_Float) return Real is (Real (Value));
      function To_F64 (Value : Real) return Long_Float is (Long_Float (Value));
      function Absolute (Value : Real) return Real is (abs Value);
      function Is_Nan (Value : Real) return Boolean is (Value /= Value);
      function Is_Finite (Value : Real) return Boolean
        is (Value >= -Real'Last and then Value <= Real'Last);
      function Sqrt (Value : Real) return Real;
      function Cbrt (Value : Real) return Real;
      function Powf (Value, Power : Real) return Real;
      function Exp (Value : Real) return Real;
      function Exp_M1 (Value : Real) return Real;
      function Ln (Value : Real) return Real;
      function Ln_1p (Value : Real) return Real;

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
   end Numerics;

   package Single is new Numerics (Float);
   package Double is new Numerics (Long_Float);
end Ricemath_Combustion;
