using System; using System.ComponentModel; using System.Collections.Generic; using System.Data;
using Microsoft.PowerPlatform.PowerAutomate.Desktop.Actions.SDK; using Microsoft.PowerPlatform.PowerAutomate.Desktop.Actions.SDK.Attributes;
namespace Modulos.Prova {
  public enum Jeito { Normal, Alto }
  [Action(Id = "Saudar", Order = 1, Category = "Textos")] [Throws("SemNome")]
  public class Saudar : ActionBase {
    [InputArgument(Order = 1)] public string Nome { get; set; }
    [InputArgument(Order = 2)] [DefaultValue(Jeito.Normal)] public Jeito Jeito { get; set; }
    [InputArgument(Order = 3)] [DefaultValue(1)] public int Vezes { get; set; }
    [OutputArgument] public string Frase { get; set; }
    [OutputArgument] public DataTable Tab { get; set; }
    public override void Execute(ActionContext c) { if (Nome == "ninguém") throw new ActionException("SemNome", "falta o nome", null); Frase = "Olá " + (Jeito == Jeito.Alto ? Nome.ToUpper() : Nome) + new string('!', Vezes); Tab = new DataTable(); Tab.Columns.Add("a"); Tab.Rows.Add("ç"); }
  }
  public class SaudarComum : ActionSelector<Saudar> { public SaudarComum() { UseName("Saudar"); ShowAll(); } }
  public class SaudarAlto : ActionSelector<Saudar> { public SaudarAlto() { UseName("SaudarAlto"); Prop(p => p.Jeito).ShouldBe(Jeito.Alto); ShowAll(); Hide(p => p.Vezes); } }
  [Action(Id = "EhPar", Category = "Contas")] [ConditionAction(ResultPropertyName = "Par")]
  public class EhPar : ActionBase { [InputArgument] public double N { get; set; } [OutputArgument] public bool Par { get; set; } [OutputArgument] public double Metade { get; set; } public override void Execute(ActionContext c) { Par = N % 2 == 0; Metade = N / 2; } }
}
