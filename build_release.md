# Como publicar uma release

O workflow `.github/workflows/release.yml` compila a DLL e publica a release sozinho quando
recebe uma **tag `v*`** (ex.: `v0.2.0`). Commits e pushes normais na `main` não disparam nada.

## Passo a passo

1. Envie o código da versão (se ainda não enviou):

   ```powershell
   git add -A; git commit -m "o que mudou"; git push
   ```

2. Crie a tag. Ela marca o commit atual, então faça isso **depois** do commit:

   ```powershell
   git tag -a v0.2.0 -m "Notas desta versão"
   ```

3. Envie a tag. **É isso que dispara o build e a release:**

   ```powershell
   git push origin v0.2.0
   ```

O `git push` sozinho **não envia tags**. Sem o passo 3 a tag fica só na sua máquina e nada é
publicado. Atalho para os passos 1 e 3 de uma vez: `git push --follow-tags` (envia os commits
e as tags anotadas).

Em uns 5 minutos a release aparece em
<https://github.com/Raulvictord/elden-minimap/releases>, com:

- `elden-minimap-v0.2.0.zip`: DLL, perfil `elden-minimap.me3`, README, licença e créditos;
- `SHA256SUMS.txt`: hashes do zip e da DLL.

O andamento do build fica na aba **Actions** do repositório.

## Dicas

- **Notas da release:** a mensagem da tag vira as notas. Para notas com várias linhas, use
  `git tag -a v0.2.0` sem `-m`: o git abre um editor para escrever.
- **Versão do projeto:** se quiser que acompanhe, mude `version = "0.2.0"` no `Cargo.toml`
  antes do commit. Não é obrigatório: o nome do zip vem da tag.
- **Errou a tag antes de enviar?** Apague com `git tag -d v0.2.0` e crie de novo.
  Depois de enviada ela já gerou a release; o mais simples é publicar a próxima
  (ex.: `v0.2.1`).
- **Não use o botão "Draft a new release" do GitHub** para criar versões: a tag criada por lá
  também dispara o workflow, mas ele falha ao tentar criar uma release que já existe, e a
  release fica sem o zip.
- **Só testar o build, sem publicar:** aba Actions → release → "Run workflow". Gera o zip
  como artefato da execução, sem criar release.
- **Custo:** o repositório é privado, e o build roda no Windows, que conta minutos do
  Actions em dobro (o plano gratuito tem 2.000 por mês). Cada release gasta uns 5 minutos,
  ou seja, uns 10 do plano.
