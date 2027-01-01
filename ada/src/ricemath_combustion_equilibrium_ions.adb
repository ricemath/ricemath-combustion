with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Equilibrium_TP;

package body Ricemath_Combustion_Equilibrium_Ions is
   use Ricemath_Combustion;
   use Data;
   package F is new Ricemath_Combustion_Floats (Real);
   package E is new
     Ricemath_Combustion_Equilibrium_TP (Real, Data, T_Range, G_RT);

   function Equilibrium_Ions_Work_Len
     (Elements, Species : Natural) return Natural
   is ((Elements + Species + 2)**2 + Elements + Species + 2 + 4 * Species);

   function Invalid (Name, Reason : String) return Status
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason);

   function Check_Charges
     (S : Data.System; Charges : Real_Array; Electron : Natural) return Status;
   function Check_Charges
     (S : Data.System; Charges : Real_Array; Electron : Natural) return Status
   is
      Count : constant Natural := S.Species'Length;
      function Atom (I, J : Natural) return Real
      is (S.Formula (S.Formula'First + I * Count + J));
   begin
      if Charges'Length /= Count
        or else not (for all V of Charges =>
                       F.Is_Finite (V) and then V = Real'Truncation (V))
        or else not (for some V of Charges => V > 0.0)
      then
         return
           Invalid
             ("charges",
              "one finite integer per species and a cation required");
      elsif Electron >= Count
        or else Charges (Charges'First + Electron) /= -1.0
        or else (for some I in 0 .. S.B'Length - 1 =>
                   Atom (I, Electron) /= 0.0)
      then
         return
           Invalid ("electron", "must index an atomless species of charge -1");
      end if;
      for J in 0 .. Count - 1 loop
         if J /= Electron
           and then not (for some I in 0 .. S.B'Length - 1 =>
                           Atom (I, J) > 0.0)
         then
            return Invalid ("formula", "only the electron may be atomless");
         end if;
      end loop;
      return (Success, 0, 0, "", "");
   end Check_Charges;

   function Equilibrium_Ions_TP
     (System     : Data.System;
      Charges    : Data.Real_Array;
      Electron   : Natural;
      T, P_Ratio : Real;
      Options    : Data.Options;
      N, Work    : in out Data.Real_Array;
      Result     : out Data.Equilibrium) return Status
   is
      Check   : constant Status := Check_Charges (System, Charges, Electron);
      --  Append the signed charge row and its zero total to the atom rows.
      Formula : aliased constant Real_Array := System.Formula.all & Charges;
      Totals  : aliased constant Real_Array := System.B.all & Real'(0.0);
      Charged : constant Data.System :=
        (System.Species, Formula'Unchecked_Access, Totals'Unchecked_Access);
      Lo, Hi  : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      declare
         Range_Check : constant Status :=
           E.Search_Range (System.Species.all, Lo, Hi);
      begin
         if Range_Check.Kind /= Success then
            return Range_Check;
         elsif not F.Is_Finite (T) or else T <= 0.0 then
            return Invalid ("t", "must be finite and greater than 0");
         elsif T < Lo or else T > Hi then
            return (Out_Of_Range, 1, 0, "t", "");
         end if;
      end;
      declare
         Input_Check : constant Status :=
           E.Check_Inputs (Charged, P_Ratio, Options, N, Work);
      begin
         if Input_Check.Kind /= Success then
            return Input_Check;
         elsif Work'Length
           < Equilibrium_Ions_Work_Len (System.B'Length, System.Species'Length)
         then
            return Invalid ("work", "shorter than equilibrium_ions_work_len");
         end if;
      end;
      return E.Equilibrium_TP (Charged, T, P_Ratio, Options, N, Work, Result);
   end Equilibrium_Ions_TP;
end Ricemath_Combustion_Equilibrium_Ions;
