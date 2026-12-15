with Ada.Containers.Indefinite_Vectors;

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
   procedure Add_Line
     (Table : in out Fixture_Table; Text, Name : String; Line : Positive);
   function Read (Path : String) return Fixture_Table;
   function Field
     (Table : Fixture_Table; Row : Fields; Name : String) return String;
   --  A dash is an absent optional number. Empty lists have no elements.
   function Number (Text : String) return Long_Float;
   function Matches
     (Table : Fixture_Table;
      Row   : Fields;
      Value : Long_Float;
      Bits  : Positive;
      Error : String := "-") return Boolean;
   type Observation (Error_Length : Positive) is record
      Value : Long_Float;
      Error : String (1 .. Error_Length);
   end record;
   procedure Replay
     (Table         : Fixture_Table;
      Function_Name : String;
      Bits          : Positive;
      Evaluate      :
        not null access function (Row : Fields) return Observation);
end Fixture_Support;
