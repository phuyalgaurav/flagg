from pathlib import Path
import json
from reportlab.pdfgen import canvas
from reportlab.lib.pagesizes import A3,landscape
from reportlab.lib.colors import HexColor
root=Path(__file__).resolve().parent.parent
contract=json.loads((root/'docs/product/contract.json').read_text())
data=json.loads((root/'.cache/design-review/review.json').read_text());out=root/'docs/artifacts/pdf/Flagg-Expanded-UI-Review.pdf';W,H=landscape(A3)
c=canvas.Canvas(str(out),pagesize=(W,H));c.setTitle('Flagg - Product UI v'+contract['version']);c.setAuthor('Flagg Product Design')
for n,(title,ids) in enumerate(data['pages'],1):
 c.setFillColor(HexColor('#0B0C0D'));c.rect(0,0,W,H,fill=1,stroke=0);c.setFont('Helvetica-Bold',18);c.setFillColor(HexColor('#D8FB55'));c.drawString(32,H-36,'FLAGG / '+title)
 c.setFont('Helvetica',10);c.setFillColor(HexColor('#ADB0B5'));c.drawString(32,H-57,'Contract v'+contract['version']+' / '+contract['updated']+' / illustrative data; design states, not a live tunnel')
 availableW=W-64;availableH=H-110;gap=24;cell=(availableW-gap*(len(ids)-1))/len(ids)
 for i,id in enumerate(ids):
  item=data['entries'][id];scale=min(cell/item['w'],availableH/item['h']);iw=item['w']*scale;ih=item['h']*scale;x=32+i*(cell+gap)+(cell-iw)/2;y=36+(availableH-ih)/2;c.drawImage(item['image'],x,y,width=iw,height=ih)
 c.setFillColor(HexColor('#ADB0B5'));c.setFont('Helvetica',9);c.drawString(32,17,'Current product contract: Windows, shared Android/iOS application, two regional relays, prepaid website passes.');c.drawRightString(W-32,17,str(n));c.showPage()
c.save();print(out)
