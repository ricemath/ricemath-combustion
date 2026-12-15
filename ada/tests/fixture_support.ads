with Ada.Containers.Indefinite_Vectors;
with Ricemath_Combustion;

--  Test data and floating point comparisons do not use SPARK proofs.

package Fixture_Support
  with SPARK_Mode => Off
is
   package Text_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Fields is Text_Vectors.Vector;
   use type Text_Vectors.Vector;
   package Row_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, Fields);
   type Fixture_Table is record
      Columns : Fields;
      Rows    : Row_Vectors.Vector;
   end record;
   Fixture_Error : exception;
   function Split
     (Text : String; Separator : Character := ASCII.HT) return Fields;
   function Parse
     (Text : String; Name : String := "fixture") return Fixture_Table;
   function Read (Path : String) return Fixture_Table;
   function Field
     (Table : Fixture_Table; Row : Fields; Name : String) return String;
   --  A dash is an absent optional number. Empty lists have no elements.
   function Number (Text : String) return Long_Float;
   function Numbers
     (Text : String; Separator : Character := ',')
      return Ricemath_Combustion.Double.Real_Array;
   function Input
     (Table : Fixture_Table; Row : Fields; Name : String) return String;
   function Matches
     (Table : Fixture_Table;
      Row   : Fields;
      Value : Long_Float;
      Bits  : Positive;
      Error : String := "-") return Boolean;
   type Replay_Report is record
      Rows, Error_Rows, X_Rows : Natural := 0;
   end record;
   type Observation
     (Kind                       : Ricemath_Combustion.Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      Value : Long_Float;
      Error : Ricemath_Combustion.Status (Kind, Name_Length, Reason_Length);
   end record;
   procedure Replay
     (Table         : Fixture_Table;
      Function_Name : String;
      Bits          : Positive;
      Evaluate      :
        not null access function
          (Row : Fields; Index : String) return Observation;
      Report        : out Replay_Report);
end Fixture_Support;
