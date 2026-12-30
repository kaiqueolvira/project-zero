using System; using System.Net; using System.Net.Http; using System.Threading.Tasks; using Newtonsoft.Json.Linq; using Microsoft.Extensions.Logging;
public class Script : ScriptBase {
  public override async Task<HttpResponseMessage> ExecuteAsync() {
    if (this.Context.OperationId == "Quebra") throw new Exception("operação de propósito"); var j = JObject.Parse(await this.Context.Request.Content.ReadAsStringAsync().ConfigureAwait(false)); j["dobro"] = (int)j["n"] * 2; this.Context.Logger.LogInformation("operação {op}", this.Context.OperationId);
    this.Context.Request.Content = CreateJsonContent(j.ToString()); var r = await this.Context.SendAsync(this.Context.Request, this.CancellationToken).ConfigureAwait(false);
    var o = JObject.Parse(await r.Content.ReadAsStringAsync().ConfigureAwait(false)); o["extra"] = new JArray("a", 1.5, true); r.Content = CreateJsonContent(o.ToString()); return r; } }
