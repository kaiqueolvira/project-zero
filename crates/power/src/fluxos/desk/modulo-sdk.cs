// Tipos que um módulo de ações usa. Os nomes seguem os da documentação pública do SDK de ações,
// para que o código e as DLLs que a pessoa já tem funcionem sem mudar nada. A implementação é própria.
using System; using System.Collections.Generic; using System.Linq.Expressions;
[assembly: System.Reflection.AssemblyVersion("1.0.0.0")]
namespace Microsoft.PowerPlatform.PowerAutomate.Desktop.Actions.SDK {
  public class ActionContext { }
  public abstract class ActionBase { public abstract void Execute(ActionContext context); }
  public class ActionException : Exception {
    public string ErrorName { get; private set; }
    public ActionException(string errorName, string message) : base(message) { ErrorName = errorName; }
    public ActionException(string errorName, string message, Exception inner) : base(message, inner) { ErrorName = errorName; }
  }
  public abstract class SeletorBase { public string Nome; public Dictionary<string, object> Fixas = new Dictionary<string, object>(); public List<string> Escondidas = new List<string>(); }
  public class RegraSeletor { SeletorBase s; string p; public RegraSeletor(SeletorBase s, string p) { this.s = s; this.p = p; } public void ShouldBe(object v) { s.Fixas[p] = v is Enum ? v.ToString() : v; } }
  public abstract class ActionSelector<T> : SeletorBase where T : ActionBase {
    static string De(LambdaExpression e) { var b = e.Body; var u = b as UnaryExpression; if (u != null) b = u.Operand; return ((MemberExpression)b).Member.Name; }
    protected void UseName(string name) { Nome = name; }
    protected RegraSeletor Prop<P>(Expression<Func<T, P>> e) { return new RegraSeletor(this, De(e)); }
    protected void ShowAll() { Escondidas.Clear(); }
    protected void Hide<P>(Expression<Func<T, P>> e) { Escondidas.Add(De(e)); }
    protected void Show<P>(Expression<Func<T, P>> e) { Escondidas.Remove(De(e)); }
  }
}
namespace Microsoft.PowerPlatform.PowerAutomate.Desktop.Actions.SDK.Attributes {
  [AttributeUsage(AttributeTargets.Class)] public class ActionAttribute : Attribute { public string Id { get; set; } public int Order { get; set; } public string FriendlyName { get; set; } public string Description { get; set; } public string Category { get; set; } }
  [AttributeUsage(AttributeTargets.Class)] public class ConditionActionAttribute : Attribute { public string ResultPropertyName { get; set; } }
  [AttributeUsage(AttributeTargets.Class)] public class GroupAttribute : Attribute { public string Name { get; set; } public int Order { get; set; } public bool IsDefault { get; set; } }
  [AttributeUsage(AttributeTargets.Class, AllowMultiple = true)] public class ThrowsAttribute : Attribute { public string Name { get; private set; } public string FriendlyName { get; set; } public string Description { get; set; } public ThrowsAttribute(string name) { Name = name; } }
  [AttributeUsage(AttributeTargets.Property)] public class InputArgumentAttribute : Attribute { public int Order { get; set; } public string FriendlyName { get; set; } public string Description { get; set; } public bool Required { get; set; } public InputArgumentAttribute() { Required = true; } }
  [AttributeUsage(AttributeTargets.Property)] public class OutputArgumentAttribute : Attribute { public int Order { get; set; } public string FriendlyName { get; set; } public string Description { get; set; } }
}
