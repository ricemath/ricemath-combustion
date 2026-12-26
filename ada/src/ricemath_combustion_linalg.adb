with Ricemath_Combustion_Floats;

package body Ricemath_Combustion_Linalg is
   use Ricemath_Combustion;
   package F is new Ricemath_Combustion_Floats (Real);
   function Invalid (Name, Reason : String) return Status
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason);
   function Inputs_Valid (N : Natural; A : Data.Real_Array) return Boolean;
   function Inputs_Valid (N : Natural; A : Data.Real_Array) return Boolean
   is (N /= 0
       and then A'Length / N = N
       and then A'Length mod N = 0
       and then not (for some V of A => not F.Is_Finite (V)));

   procedure Swap_Rows (N, K, P : Natural; A, B : in out Data.Real_Array);
   procedure Swap_Rows (N, K, P : Natural; A, B : in out Data.Real_Array) is
      Temp : Real;
   begin
      goto Done;
      <<Done>> null;
      for J in 0 .. N - 1 loop
         Temp := A (A'First + K * N + J);
         A (A'First + K * N + J) := A (A'First + P * N + J);
         A (A'First + P * N + J) := Temp;
      end loop;
      Temp := B (B'First + K);
      B (B'First + K) := B (B'First + P);
      B (B'First + P) := Temp;
   end Swap_Rows;

   procedure Eliminate_Below (N, K : Natural; A, B : in out Data.Real_Array);
   procedure Eliminate_Below (N, K : Natural; A, B : in out Data.Real_Array) is
      Factor : Real;
   begin
      for I in K + 1 .. N - 1 loop
         Factor := A (A'First + I * N + K) / A (A'First + K * N + K);
         for J in K .. N - 1 loop
            A (A'First + I * N + J) :=
              A (A'First + I * N + J) - Factor * A (A'First + K * N + J);
         end loop;
         B (B'First + I) := B (B'First + I) - Factor * B (B'First + K);
      end loop;
   end Eliminate_Below;

   --  Pivot and eliminate column K; False when the pivot is zero.
   function Eliminate_Column
     (N, K : Natural; A, B : in out Data.Real_Array) return Boolean;
   function Eliminate_Column
     (N, K : Natural; A, B : in out Data.Real_Array) return Boolean
   is
      Best, Temp : Real := 0.0;
      P          : Natural := K;
   begin
      for I in K .. N - 1 loop
         Temp := abs A (A'First + I * N + K);
         if Temp > Best then
            Best := Temp;
            P := I;
         end if;
      end loop;
      if Best = 0.0 then
         return False;
      end if;
      if P /= K then
         Swap_Rows (N, K, P, A, B);
      end if;
      Eliminate_Below (N, K, A, B);
      return True;
   end Eliminate_Column;

   procedure Back_Substitute
     (N : Natural; A : Data.Real_Array; B : in out Data.Real_Array);
   procedure Back_Substitute
     (N : Natural; A : Data.Real_Array; B : in out Data.Real_Array)
   is
      Sum : Real;
   begin
      for K in reverse 0 .. N - 1 loop
         Sum := B (B'First + K);
         for J in K + 1 .. N - 1 loop
            Sum := Sum - A (A'First + K * N + J) * B (B'First + J);
         end loop;
         B (B'First + K) := Sum / A (A'First + K * N + K);
      end loop;
   end Back_Substitute;

   function Solve_Dense
     (N : Natural; A, B : in out Data.Real_Array) return Status is
   begin
      if not Inputs_Valid (N, A) then
         return Invalid ("a", "must hold n * n finite values, n at least 1");
      end if;
      if B'Length /= N or else (for some V of B => not F.Is_Finite (V)) then
         return Invalid ("b", "must hold n finite values");
      end if;
      for K in 0 .. N - 1 loop
         if not Eliminate_Column (N, K, A, B) then
            return (Singular, 0, 0, "", "");
         end if;
      end loop;
      Back_Substitute (N, A, B);
      return (Success, 0, 0, "", "");
   end Solve_Dense;
end Ricemath_Combustion_Linalg;
