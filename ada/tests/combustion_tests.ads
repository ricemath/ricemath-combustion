with AUnit;
with AUnit.Test_Cases;

package Combustion_Tests is
   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   function Name (Item : Test) return AUnit.Message_String;
   overriding
   procedure Register_Tests (Item : in out Test);
end Combustion_Tests;
