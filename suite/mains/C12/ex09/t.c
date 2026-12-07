#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_foreach(t_list *begin, void (*f)(void *));
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
static void show(void *p){ printf("%s ", (char *)p); }
int main(void){
    t_list *h = mk("a", mk("b", 0));
    ft_list_foreach(h, show);
    printf("\n");
    free(h->next); free(h);
    return 0;
}
