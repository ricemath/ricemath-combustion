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
end Ricemath_Combustion;
