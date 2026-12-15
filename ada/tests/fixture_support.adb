with Ada.Text_IO;
with Ada.Containers;
with Ricemath_Combustion_Floats;
with Ada.Strings.Fixed;
with Ada.Characters.Handling;

package body Fixture_Support is
   use type Ada.Containers.Count_Type;
   package F is new Ricemath_Combustion_Floats (Long_Float);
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
     (Table : in out Fixture_Table; Text, Name : String; Line : Positive)
   is
      Values : constant Fields := Split (Text);
   begin
      if Text'Length > 0 and then Text (Text'First) = '#' then
         return;
      elsif Table.Columns.Is_Empty then
         Table.Columns := Values;
      elsif Values.Length /= Table.Columns.Length then
         raise Fixture_Error
           with
             Name
             & ":"
             & Ada.Strings.Fixed.Trim (Line'Image, Ada.Strings.Both)
             & ": wrong field count";
      else
         Table.Rows.Append (Values);
      end if;
   end Add_Line;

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

   procedure Replay
     (Table         : Fixture_Table;
      Function_Name : String;
      Bits          : Positive;
      Evaluate      :
        not null access function (Row : Fields) return Observation)
   is
      Count : Natural := 0;
   begin
      for Row of Table.Rows loop
         if Field (Table, Row, "function") = Function_Name then
            declare
               Got : constant Observation := Evaluate (Row);
            begin
               Count := Count + 1;
               if not Matches (Table, Row, Got.Value, Bits, Got.Error) then
                  raise Fixture_Error
                    with
                      Function_Name
                      & " "
                      & Field (Table, Row, "case")
                      & " index="
                      & Field (Table, Row, "index")
                      & ": replay failed";
               end if;
            end;
         end if;
      end loop;
      if Count = 0 then
         raise Fixture_Error with Function_Name & ": no rows";
      end if;
   end Replay;
end Fixture_Support;
