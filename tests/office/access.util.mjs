// Arquivos do Access montados à mão, sem abrir o Access: modelo .accdt (texto por objeto, dentro de um zip) e .accdb com desenho binário.
// O .accdb é criado pelo driver ODBC; o desenho vai na tabela onde o Access guarda formulários, no formato que a biblioteca jetdb documenta.
import { python } from './util.mjs'; import { execFileSync } from 'node:child_process'; import { writeFileSync } from 'node:fs'; import { join } from 'node:path';
const obj = (t, n) => `<?xml version="1.0" encoding="UTF-8"?><AccessObject xmlns="http://schemas.microsoft.com/office/accessservices/2009/04/object-metadata"><Type>${t}</Type><Name>${n}</Name></AccessObject>`;
const esc = s => s.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/\r?\n/g, '\\015\\012');
const eventoMacro = (n, acoes) => `${n}EmMacro = Begin\nVersion =196611\nColumnsShown =8\n${acoes.map(([a, ...p]) => `Begin\nAction ="${a}"\n${p.map(x => `Argument ="${esc(x)}"`).join('\n')}\nEnd`).join('\n')}\nEnd`;
const FORM = `Version =20
VersionRequired =20
Begin Form
    AllowDeletions = NotDefault
    Width =9000
    RecordSource ="SELECT Fornecedores.* FROM Fornecedores WHERE Ativo=True ORDER BY Nome;"
    Caption ="Cadastro de fornecedores"
    OnLoad ="[Event Procedure]"
    GUID = Begin
        0x00112233445566778899aabbccddeeff
    End
    Begin
        Begin Label
            FontSize =11
            FontName ="Calibri"
        End
        Begin TextBox
            FontSize =11
        End
        Begin FormHeader
            Height =600
            BackColor =15064278
            Name ="Cab"
            Begin
                Begin Label
                    Left =60
                    Top =60
                    Width =5000
                    Height =480
                    FontSize =18
                    FontWeight =700
                    ForeColor =255
                    Name ="Titulo"
                    Caption ="Fornecedores && parceiros"
                End
            End
        End
        Begin Section
            Height =4500
            Name ="Detalhe"
            Begin
                Begin TextBox
                    Left =1800
                    Top =150
                    Width =3000
                    Height =315
                    Name ="Nome"
                    ControlSource ="Nome"
                    ControlTipText ="Nome do "
                        "fornecedor"
                    AfterUpdate ="[Event Procedure]"
                    Begin
                        Begin Label
                            Left =60
                            Top =150
                            Width =1600
                            Height =315
                            Name ="R1"
                            Caption ="&Nome"
                        End
                    End
                End
                Begin ComboBox
                    ColumnCount =2
                    Left =1800
                    Top =600
                    Width =3000
                    Height =315
                    Name ="Categoria"
                    ControlSource ="Categoria"
                    RowSourceType ="Table/Query"
                    RowSource ="SELECT Categorias.Codigo, Categorias.Titulo FROM Categorias ORDER BY Titulo;"
                    ColumnWidths ="0;2880"
                    LimitToList =-1
                End
                Begin TextBox
                    Left =1800
                    Top =1050
                    Width =3000
                    Height =315
                    Name ="Dobro"
                    ControlSource ="=IIf([Limite]>0,[Limite]*2,0)"
                    Format ="Standard"
                    DecimalPlaces =2
                End
                Begin TabControl
                    Left =60
                    Top =1500
                    Width =6000
                    Height =1500
                    Name ="Abas"
                    Begin
                        Begin Page
                            Name ="P1"
                            Caption ="Contato"
                            Begin
                                Begin TextBox
                                    Left =1800
                                    Top =2000
                                    Width =3000
                                    Height =315
                                    Name ="Cidade"
                                    ControlSource ="Cidade"
                                End
                            End
                        End
                        Begin Page
                            Name ="P2"
                            Caption ="Outros"
                        End
                    End
                End
                Begin CommandButton
                    Left =60
                    Top =3200
                    Width =1800
                    Height =400
                    Name ="Subir"
                    Caption ="Subir limite"
                    ${eventoMacro('OnClick', [['SetValue', '[Limite]', '[Limite]+10'], ['RunCommand', '97'], ['MsgBox', '="Limite de " & [Nome]', '-1', '0', 'Pronto']])}
                End
                Begin CommandButton
                    Left =2000
                    Top =3200
                    Width =1800
                    Height =400
                    Name ="Resumo"
                    Caption ="Resumo"
                    OnClick ="Mostra tudo"
                End
                Begin CustomControl
                    Left =4000
                    Top =3200
                    Width =900
                    Height =400
                    Name ="Terceiro"
                End
            End
        End
        Begin FormFooter
            Height =0
            Name ="Rod"
        End
    End
End
CodeBehindForm
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = True
Option Compare Database
Option Explicit

Private Sub Form_Load()
    Me.Caption = "Aberto pelo código"
End Sub

Private Sub Nome_AfterUpdate()
    Me!Cidade = Triplo(2) & " vezes"
End Sub

Private Function Triplo(n)
    Triplo = n * 3
End Function
`;
const REL = `Version =20
Begin Report
    Width =9000
    RecordSource ="Fornecedores"
    Caption ="Fornecedores por cidade"
    Begin
        Begin BreakLevel
            GroupHeader = NotDefault
            GroupFooter = NotDefault
            ControlSource ="Cidade"
        End
        Begin BreakLevel
            SortOrder = NotDefault
            ControlSource ="Nome"
        End
        Begin PageHeader
            Height =500
            Name ="CabPag"
            Begin
                Begin Label
                    Width =5000
                    Height =400
                    FontSize =16
                    Name ="T"
                    Caption ="Lista"
                End
            End
        End
        Begin BreakHeader
            Height =400
            Name ="G1"
            Begin
                Begin TextBox
                    Width =3000
                    Height =300
                    FontWeight =700
                    Name ="GC"
                    ControlSource ="Cidade"
                End
            End
        End
        Begin Section
            Height =320
            Name ="Det"
            Begin
                Begin TextBox
                    Left =400
                    Width =3000
                    Height =300
                    Name ="N"
                    ControlSource ="Nome"
                End
                Begin TextBox
                    Left =4000
                    Width =1500
                    Height =300
                    TextAlign =3
                    Name ="L"
                    ControlSource ="Limite"
                    Format ="Currency"
                End
            End
        End
        Begin BreakFooter
            Height =400
            Name ="G1R"
            Begin
                Begin TextBox
                    Left =4000
                    Width =1500
                    Height =300
                    TextAlign =3
                    Name ="S"
                    ControlSource ="=Sum([Limite])"
                    Format ="Currency"
                End
            End
        End
        Begin PageFooter
            Height =400
            Name ="RodPag"
            Begin
                Begin TextBox
                    Width =4000
                    Height =300
                    Name ="P"
                    ControlSource ="=\\"Página \\" & [Page] & \\" de \\" & [Pages]"
                End
            End
        End
    End
End
`;
const AXL = `<?xml version="1.0" encoding="UTF-16" standalone="no"?>\n<UserInterfaceMacro xmlns="http://schemas.microsoft.com/office/accessservices/2009/11/application"><Statements><Comment>Resumo do cadastro</Comment><ConditionalBlock><If><Condition>DCount("*","Fornecedores")&gt;2</Condition><Statements><Action Name="SetTempVar"><Argument Name="Name">Total</Argument><Argument Name="Expression">DCount("*","Fornecedores")</Argument></Action><Action Name="MessageBox"><Argument Name="Message">="São " &amp; [TempVars]![Total]</Argument></Action></Statements></If><Else><Statements><Action Name="Beep"/></Statements></Else></ConditionalBlock><Action Name="ShowToolbar"><Argument Name="ToolbarName">Antiga</Argument></Action></Statements></UserInterfaceMacro>`;
const corta = (s, n) => s.match(new RegExp(`[\\s\\S]{1,${n}}`, 'g'));
const MACRO = `Version =196611\nColumnsShown =0\n${corta(AXL, 240).map(p => `Begin\nComment ="_AXL:${esc(p)}"\nEnd`).join('\n')}\n`;
const CONS = `Operation =1\nOption =0\nWhere ="(((Fornecedores.Limite)>=100))"\nBegin InputTables\nName ="Fornecedores"\nName ="Categorias"\nEnd\nBegin OutputColumns\nExpression ="Fornecedores.Nome"\nAlias ="Tipo"\nExpression ="Categorias.Titulo"\nEnd\nBegin Joins\nLeftTable ="Categorias"\nRightTable ="Fornecedores"\nExpression ="Categorias.Codigo = Fornecedores.Categoria"\nFlag =1\nEnd\nBegin OrderBy\nExpression ="Fornecedores.Nome"\nFlag =1\nEnd\ndbBoolean "ReturnsRecords" ="-1"\n`;
const campo = (n, t, j, x = '') => `<xsd:element name="${n}" minOccurs="0" od:jetType="${j}" od:sqlSType="${j}" ${x}${t ? `type="xsd:${t}"/>` : '><xsd:simpleType><xsd:restriction base="xsd:string"><xsd:maxLength value="80"/></xsd:restriction></xsd:simpleType></xsd:element>'}`;
const xsd = (n, ch, cs) => `<?xml version="1.0" encoding="UTF-8"?><xsd:schema xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:od="urn:schemas-microsoft-com:officedata"><xsd:element name="dataroot"><xsd:complexType><xsd:sequence><xsd:element ref="${n}" minOccurs="0" maxOccurs="unbounded"/></xsd:sequence></xsd:complexType></xsd:element><xsd:element name="${n}"><xsd:annotation><xsd:appinfo><od:index index-name="PrimaryKey" index-key="${ch} " primary="yes" unique="yes" clustered="no" order="asc"/></xsd:appinfo></xsd:annotation><xsd:complexType><xsd:sequence>${cs}</xsd:sequence></xsd:complexType></xsd:element></xsd:schema>`;
const dados = (n, ls) => `<?xml version="1.0" encoding="UTF-8"?><dataroot xmlns:od="urn:schemas-microsoft-com:officedata">${ls.map(l => `<${n}>${Object.entries(l).map(([k, v]) => `<${k}>${v}</${k}>`).join('')}</${n}>`).join('')}</dataroot>`;
const F = [[1, 'Aço Bom', 'A', 'Goiânia', 100, 1], [2, 'Bela Vista', 'B', 'Goiânia', 250, 1], [3, 'Casa Nova', 'A', 'Anápolis', 50, 1], [4, 'Parada', 'B', 'Anápolis', 900, 0]].map(([ID, Nome, Categoria, Cidade, Limite, Ativo]) => ({ ID, Nome, Categoria, Cidade, Limite, Ativo }));
export function accdt(p) {
  const b = 'template/database/objects/'; const z = { '[Content_Types].xml': '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/></Types>', 'template/templateMetadata.xml': '<Template/>', [b + 'table1.xsd']: xsd('Fornecedores', 'ID', campo('ID', 'int', 'autonumber', 'od:autoUnique="yes" ') + campo('Nome', '', 'text') + campo('Categoria', '', 'text') + campo('Cidade', '', 'text') + campo('Limite', 'double', 'currency') + campo('Ativo', 'boolean', 'yesno')), [b + 'properties/table1.xml']: obj('Table', 'Fornecedores'), [b + 'sampleData/table1.xml']: dados('Fornecedores', F), [b + 'table2.xsd']: xsd('Categorias', 'Codigo', campo('Codigo', '', 'text') + campo('Titulo', '', 'text')), [b + 'properties/table2.xml']: obj('Table', 'Categorias'), [b + 'sampleData/table2.xml']: dados('Categorias', [{ Codigo: 'A', Titulo: 'Metais' }, { Codigo: 'B', Titulo: 'Decoração' }]), [b + 'form1.txt']: FORM, [b + 'properties/form1.xml']: obj('Form', 'Cadastro'), [b + 'report1.txt']: REL, [b + 'properties/report1.xml']: obj('Report', 'Por cidade'), [b + 'macro1.txt']: MACRO, [b + 'properties/macro1.xml']: obj('Macro', 'Mostra tudo'), [b + 'query1.txt']: CONS, [b + 'properties/query1.xml']: obj('Query', 'Grandes'), [b + 'module1.txt']: 'Attribute VB_Name = "Contas"\nOption Compare Database\n\nPublic Function Metade(n)\n    Metade = n / 2\nEnd Function\n', [b + 'properties/module1.xml']: obj('Module', 'Contas') };
  z['template/database/relationships.xml'] = dados('MSysRelationships', [{ ccolumn: 1, grbit: 256, icolumn: 0, szColumn: 'Categoria', szObject: 'Fornecedores', szReferencedColumn: 'Codigo', szReferencedObject: 'Categorias', szRelationship: 'CategoriasFornecedores' }]);
  const j = p + '.json'; writeFileSync(j, JSON.stringify(Object.fromEntries(Object.entries(z).map(([k, v]) => [k, /\.txt$/.test(k) ? '\ufeff' + v.replace(/\r?\n/g, '\r\n') : v])))); python("import zipfile\nz=zipfile.ZipFile(sys.argv[2],'w',zipfile.ZIP_DEFLATED)\nfor k,v in json.load(open(sys.argv[1],encoding='utf-8')).items(): z.writestr(k,v.encode('utf-16-le' if k.endswith('.txt') else 'utf-8'))\nz.close();print('1')", j, p); return p;
}
export const TEXTOS = { FORM, REL, MACRO };
// ---- .accdb ----
const u16 = n => { const b = Buffer.alloc(2); b.writeUInt16LE(n); return b; }, u32 = n => { const b = Buffer.alloc(4); b.writeUInt32LE(n >>> 0); return b; }, W = s => Buffer.from(s, 'utf16le');
const ID = { Caption: 0x11, ColumnWidths: 0x12, Name: 0x14, ControlSource: 0x1b, RowSource: 0x5b, RecordSource: 0x9c, OnClick: 0x7e, OnLoad: 0x7f, Left: 0x36, Top: 0x8d, Width: 0x96, Height: 0x2c, OptionValue: 0x3a, DefaultView: 0x93, ColumnCount: 0x46, FontWeight: 0x25, BackColor: 0x1c };
/** Um nó: propriedades e, no fim da última, quantos nós vêm dentro. */
const grupo = (ps, f) => { const e = Object.entries(ps); return Buffer.concat([...e.map(([k, v], i) => { const t = typeof v === 'string', d = t ? W(v) : u32(v); return Buffer.concat([u16(ID[k]), u32(t ? 10 : 3), u32(0), u32(d.length), d, u32(i < e.length - 1 ? i + 1 : f.length ? 255 : 253)]); }), ...(f.length ? [u16(f.length), ...f] : [])]); };
const no = (t, ps, ...f) => Buffer.concat([u16(t), u32(0), grupo(ps, f)]), blob = (ps, ...f) => Buffer.concat([Buffer.alloc(14), grupo(ps, f)]);
const dir = (...n) => Buffer.concat([u32(0), ...n.map((x, i) => { const p = Buffer.concat([W(x), u16(i), u16(0)]); return Buffer.concat([Buffer.from([4, p.length]), p]); })]);
export function accdb(p) {
  const form = blob({ RecordSource: 'Clientela', Caption: 'Vindo do binário', Width: 7000, OnLoad: '[Event Procedure]' }, no(0x98, { Name: 'Detalhe', Height: 3000 }, no(0x6d, { Name: 'Nome', ControlSource: 'Nome', Left: 1500, Top: 150, Width: 3000, Height: 300 }), no(0x64, { Name: 'R1', Caption: '&Nome', Left: 60, Top: 150, Width: 1300, Height: 300 }), no(0x6b, { Name: 'Porte', ControlSource: 'Porte', Left: 60, Top: 700, Width: 4000, Height: 800 }), no(0x69, { Name: 'O1', OptionValue: 1, Left: 200, Top: 900, Width: 260, Height: 240 }), no(0x64, { Name: 'OR1', Caption: 'Pequeno', Left: 500, Top: 870, Width: 900, Height: 240 }), no(0x69, { Name: 'O2', OptionValue: 2, Left: 1800, Top: 900, Width: 260, Height: 240 }), no(0x64, { Name: 'OR2', Caption: 'Grande', Left: 2100, Top: 870, Width: 900, Height: 240 }), no(0x68, { Name: 'B', Caption: 'Avisar', Left: 60, Top: 1800, Width: 1500, Height: 400, OnClick: 'Aviso' })));
  const rel = blob({ RecordSource: 'Clientela', Caption: 'Lista', Width: 8000 }, no(0x9b, { Name: 'Cab', Height: 400 }, no(0x64, { Name: 'T', Caption: 'Clientela', Left: 0, Top: 0, Width: 3000, Height: 300 })), no(0x9d, { Name: 'G', Height: 350 }, no(0x6d, { Name: 'GP', ControlSource: 'Porte', Left: 0, Top: 0, Width: 2000, Height: 300 })), no(0x98, { Name: 'Det', Height: 320 }, no(0x6d, { Name: 'N', ControlSource: 'Nome', Left: 300, Top: 0, Width: 3000, Height: 300 })));
  const mac = Buffer.concat([Buffer.alloc(8), ...corta('<?xml version="1.0"?><UserInterfaceMacro><Statements><Action Name="MessageBox"><Argument Name="Message">Oi do Access</Argument></Action></Statements></UserInterfaceMacro>', 100).map(c => { const b = W('_AXL:' + c); return Buffer.concat([u16(b.length + 2), b]); })]);
  const S = [[1, 1, 'MSysAccessStorage_ROOT', 1], [2, 1, 'Forms', 1], [3, 2, 'DirData', 2, dir('Ficha')], [4, 2, '0', 1], [5, 4, 'Blob', 2, form], [6, 1, 'Reports', 1], [7, 6, 'DirData', 2, dir('Lista')], [8, 6, '0', 1], [9, 8, 'Blob', 2, rel], [10, 1, 'Scripts', 1], [11, 10, 'DirData', 2, dir('Aviso', '~TMPCLPMacro')], [12, 10, '0', 1], [13, 12, 'Blob', 2, mac]].map(([id, pai, nome, tipo, d]) => ({ id, pai, nome, tipo, d: d ? d.toString('base64') : '' }));
  const j = p + '.json', s = p + '.ps1'; writeFileSync(j, JSON.stringify({ f: p, s: S })); writeFileSync(s, `param($j)\n$ErrorActionPreference='Stop'; $o=Get-Content $j -Raw -Encoding UTF8 | ConvertFrom-Json; $f=$o.f\n$x=New-Object -ComObject ADOX.Catalog; [void]$x.Create("Provider=Microsoft.ACE.OLEDB.12.0;Data Source=$f"); $x.ActiveConnection.Close()\n$k=New-Object System.Data.Odbc.OdbcConnection "Driver={Microsoft Access Driver (*.mdb, *.accdb)};DBQ=$f;"; $k.Open()\nfunction Faz($t){ $m=$k.CreateCommand(); $m.CommandText=$t; [void]$m.ExecuteNonQuery() }\nFaz 'CREATE TABLE Clientela (ID COUNTER PRIMARY KEY, Nome TEXT(60), Porte INTEGER)'; Faz "INSERT INTO Clientela (Nome,Porte) VALUES ('Zeta',2)"; Faz "INSERT INTO Clientela (Nome,Porte) VALUES ('Alfa',1)"; Faz 'CREATE VIEW Maiores AS SELECT Nome FROM Clientela WHERE Porte > 1'; Faz 'CREATE VIEW AsMaiores AS SELECT Nome FROM Maiores'; Faz 'CREATE PROCEDURE Cruzada AS TRANSFORM Count(Clientela.ID) AS Quantos SELECT Clientela.Nome FROM Clientela GROUP BY Clientela.Nome PIVOT Clientela.Porte'; Faz "CREATE PROCEDURE Aumenta AS UPDATE Clientela SET Clientela.Porte = Clientela.Porte + 1 WHERE Clientela.Nome LIKE 'Z*'"\nFaz 'CREATE TABLE MSysAccessStorage (DateCreate DATETIME, DateUpdate DATETIME, Id INTEGER, Lv LONGBINARY, [Name] TEXT(128), ParentId INTEGER, [Type] INTEGER)'\nforeach($e in $o.s){ $m=$k.CreateCommand(); $m.CommandText='INSERT INTO MSysAccessStorage (Id,ParentId,[Name],[Type],Lv) VALUES (?,?,?,?,?)'; [void]$m.Parameters.AddWithValue('a',[int]$e.id); [void]$m.Parameters.AddWithValue('b',[int]$e.pai); [void]$m.Parameters.AddWithValue('c',[string]$e.nome); [void]$m.Parameters.AddWithValue('d',[int]$e.tipo); $q=$m.Parameters.Add('e',[System.Data.Odbc.OdbcType]::Image); if($e.d){ $q.Value=[Convert]::FromBase64String($e.d) } else { $q.Value=[DBNull]::Value }; [void]$m.ExecuteNonQuery() }\n$k.Close()\n`); execFileSync('powershell', ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', s, '-j', j], { windowsHide: true, stdio: 'pipe', timeout: 90000 }); return p;
}
