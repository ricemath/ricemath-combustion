with Ada.Text_IO;
with Ada.Containers;
with Ricemath_Combustion_Floats;
with Ada.Strings.Fixed;
with Ada.Characters.Handling;

package body Fixture_Support is
   use type Ada.Containers.Count_Type;
   package F is new Ricemath_Combustion_Floats (Long_Float);
   package D renames Ricemath_Combustion.Double;
   function Split
     (Text : String; Separator : Character := ASCII.HT) return Fields
   is
      Result : Fields;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Separator then
            Result.Append (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Text (First .. Text'Last));
      return Result;
   end Split;

   procedure Add_Line
     (Table : in out Fixture_Table; Text, Name : String; Line : Positive);
   procedure Add_Line
     (Table : in out Fixture_Table; Text, Name : String; Line : Positive)
   is
      Values : constant Fields := Split (Text);
   begin
      if Text'Length > 0 and then Text (Text'First) = '#' then
         return;
      elsif Table.Columns.Is_Empty then
         Table.Columns := Values;
      elsif Values.Length /= Table.Columns.Length then
         declare
            Image : constant String := Line'Image;
         begin
            raise Fixture_Error
              with
                Name & ":" & Image (2 .. Image'Last) & ": wrong field count";
         end;
      else
         Table.Rows.Append (Values);
      end if;
   end Add_Line;

   function Parse
     (Text : String; Name : String := "fixture") return Fixture_Table
   is
      Result : Fixture_Table;
      Lines  : constant Fields := Split (Text, ASCII.LF);
   begin
      for I in Lines.First_Index .. Lines.Last_Index loop
         if I /= Lines.Last_Index or else Lines.Element (I) /= "" then
            Add_Line (Result, Lines.Element (I), Name, I);
         end if;
      end loop;
      if Result.Columns.Is_Empty then
         raise Fixture_Error with Name & ": no header";
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Fixture_Table is
      File   : Ada.Text_IO.File_Type;
      Result : Fixture_Table;
      Line   : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Line := Line + 1;
         Add_Line (Result, Ada.Text_IO.Get_Line (File), Path, Line);
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Columns.Is_Empty then
         raise Fixture_Error with Path & ": no header";
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Field
     (Table : Fixture_Table; Row : Fields; Name : String) return String is
   begin
      for I in Table.Columns.First_Index .. Table.Columns.Last_Index loop
         if Table.Columns.Element (I) = Name then
            return Row.Element (I);
         end if;
      end loop;
      raise Fixture_Error with "missing column: " & Name;
   end Field;

   function Number (Text : String) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      if Lower = "nan" then
         return F.Nan;
      elsif Lower = "inf" or else Lower = "+inf" then
         return F.Infinity;
      elsif Lower = "-inf" then
         return -F.Infinity;
      else
         return Long_Float'Value (Text);
      end if;
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number: " & Text;
   end Number;

   function Numbers
     (Text : String; Separator : Character := ',') return D.Real_Array
   is
      Values : constant Fields := Split (Text, Separator);
      Result : D.Real_Array (1 .. Natural (Values.Length));
   begin
      if Text = "" or else Text = "-" then
         return [1 .. 0 => 0.0];
      end if;
      for I in Result'Range loop
         Result (I) := Number (Values.Element (I));
      end loop;
      return Result;
   end Numbers;

   function Input
     (Table : Fixture_Table; Row : Fields; Name : String) return String
   is
      Values : constant Fields := Split (Field (Table, Row, "inputs"), ';');
   begin
      for Value of Values loop
         declare
            Cut : constant Natural := Ada.Strings.Fixed.Index (Value, "=");
         begin
            if Cut > 0 and then Value (Value'First .. Cut - 1) = Name then
               return Value (Cut + 1 .. Value'Last);
            end if;
         end;
      end loop;
      raise Fixture_Error with "missing input: " & Name;
   end Input;

   function Matches
     (Table : Fixture_Table;
      Row   : Fields;
      Value : Long_Float;
      Bits  : Positive;
      Error : String := "-") return Boolean
   is
      function Get (Name : String) return String
      is (Field (Table, Row, Name));
      Unit : constant Long_Float :=
        (if Get ("unit") = "eps" then 2.0**(1 - Bits) else 1.0);
   begin
      if Get ("error") /= "-" then
         return Error = Get ("error");
      elsif Error /= "-" or else not F.Is_Finite (Value) then
         return False;
      end if;
      declare
         Oracle : constant Long_Float := Number (Get ("o"));
         Bound  : constant Long_Float :=
           Number (Get ("k")) * Unit * Number (Get ("scale"));
         X      : constant String := Get ("x");
      begin
         return
           abs (Value - Oracle) <= Bound
           and then (X = "-"
                     or else abs (Value - Number (X))
                             <= Bound + abs (Number (X) - Oracle));
      end;
   end Matches;

   function Error_Name (Error : Ricemath_Combustion.Status) return String;
   function Error_Name (Error : Ricemath_Combustion.Status) return String is
      use Ricemath_Combustion;
   begin
      return
        (case Error.Kind is
           when Success        => "-",
           when Invalid_Input  => "InvalidInput:" & Error.Name,
           when Out_Of_Range   => "OutOfRange:" & Error.Name,
           when No_Solution    => "NoSolution",
           when No_Convergence => "NoConvergence",
           when Singular       => "Singular");
   end Error_Name;

   procedure Replay
     (Table         : Fixture_Table;
      Function_Name : String;
      Bits          : Positive;
      Evaluate      :
        not null access function
          (Row : Fields; Index : String) return Observation;
      Report        : out Replay_Report)
   is
      use Ricemath_Combustion;
   begin
      Report := (others => 0);
      for Row of Table.Rows loop
         if Field (Table, Row, "function") = Function_Name then
            declare
               Got : constant Observation :=
                 Evaluate (Row, Field (Table, Row, "index"));
            begin
               Report.Rows := Report.Rows + 1;
               if not Matches
                        (Table, Row, Got.Value, Bits, Error_Name (Got.Error))
               then
                  raise Fixture_Error
                    with
                      Function_Name
                      & " "
                      & Field (Table, Row, "case")
                      & " index="
                      & Field (Table, Row, "index")
                      & ": replay failed";
               end if;
               if Got.Error.Kind /= Success then
                  Report.Error_Rows := Report.Error_Rows + 1;
               elsif Field (Table, Row, "x") /= "-" then
                  Report.X_Rows := Report.X_Rows + 1;
               end if;
            end;
         end if;
      end loop;
      if Report.Rows = 0 then
         raise Fixture_Error with Function_Name & ": no rows";
      end if;
   end Replay;
end Fixture_Support;
